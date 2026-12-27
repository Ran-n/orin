/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:46.808261
+ Revised: 	2026/12/27 02:22:18.593835
*/

//! Building the workspace for a new window and starting what runs beside it.

use super::{SettingsFile, Startup, Workspace, assembly::AgentSetup};
mod parts;

use crate::{
    agent_list::AgentList,
    driver::Driver,
    orin_account::OrinAccount,
    shared::SharedAccess,
    theme,
    update_actions::{FIRST_CHECK, UpdateBar, UpdateBarEvent},
};
use gpui::{App, Context, Window};
use orin_account::preferences::Window as LayoutWindow;
use orin_agents::ModelCache;
#[cfg(feature = "agent-fixture")]
use orin_agents::Provider;
use orin_process::background::Workers;
use orin_settings::Page;

const WORKER_THREADS: usize = 2;
const WORKER_QUEUE: usize = 32;
const NO_WORKERS: &str = "Orin could not start its background workers. Close it and try again.";
const NO_DRIVER: &str = "The UI test driver could not start.";

impl Workspace {
    pub fn new(startup: Startup, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let opened = startup.options.project.clone();
        let project = opened.or_else(|| startup.settings.project.clone());
        let (chat, newer_data) = (startup.options.chat, startup.newer_data);
        let mut workspace = Self::idle(startup, window, cx);
        workspace.initialize(window, cx);
        if newer_data {
            workspace.update_bar.update(cx, UpdateBar::newer_data_met);
        }
        workspace.prepare_chats(cx);
        if chat {
            workspace.chat_at_start(window);
        }
        match project {
            Some(path) => workspace.open_project(path, cx),
            // Like VS Code, a start without a folder shows the Welcome page.
            None if workspace.settings(cx).page.is_none() => {
                workspace.shared.as_mut(cx).settings.page = Some(Page::Welcome);
            }
            None => {}
        }
        workspace
    }

    /// The workspace before anything is open or running.
    pub(super) fn idle(startup: Startup, window: &mut Window, cx: &mut Context<Self>) -> Self {
        theme::apply(&startup.settings.appearance);
        let environment = parts::account_environment(&startup.settings, &startup.options);
        let (base, receiver) =
            parts::new_base(startup.settings, startup.error, &startup.options, cx);
        let agents = AgentSetup {
            providers: startup.providers,
            environment,
        };
        // Shortcuts work from the first frame.
        window.focus(&base.focus);
        let components = Self::build_components(&base, agents, window, cx);
        let models = ModelCache::path_beside(startup.store.path());
        components
            .agent_list
            .update(cx, |list, _| list.use_model_cache(models, startup.models));
        let settings_file = if startup.writable {
            SettingsFile::Saving
        } else {
            SettingsFile::Unread
        };
        let retained = parts::Retained {
            store: startup.store,
            settings_file,
            receiver,
            test_driver: startup.options.test_driver,
            settings_path: startup.options.settings,
            scale_factor: window.scale_factor(),
        };
        parts::assemble(base, components, retained, cx)
    }

    fn initialize(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.start_workers(cx);
        self.check_recovery(cx);
        if self.test_driver {
            self.start_test_driver(cx);
        }
        self.update_bar
            .update(cx, |bar, cx| bar.schedule_update_check(FIRST_CHECK, cx));
        Self::shut_down_on_close(window, cx);
        Self::shut_down_on_session_end(window, cx);
        Self::start_ticking(window, cx);
        self.warm_grammars(window, cx);
        Self::connect_sync(window, cx);
        // The account's requests at start-up, if signed in, and the look at the engines' models:
        // after the first frame.
        let (account, agents) = (self.orin_account.clone(), self.agent_list.clone());
        window.on_next_frame(move |_, cx| {
            account.update(cx, OrinAccount::check_at_start);
            agents.update(cx, AgentList::warm_models);
        });
    }

    /// The window coming back, which fetches the account's preferences when they are old.
    fn connect_sync(window: &mut Window, cx: &mut Context<Self>) {
        cx.observe_window_activation(window, |view, window, cx| {
            if window.is_window_active() {
                view.orin_account.update(cx, OrinAccount::window_focused);
            }
        })
        .detach();
    }

    /// Whether a synced layout must wait, as the sync reads it: a permission request or an
    /// unsaved edit is on screen. Kept as the window draws, without a redraw of its own.
    pub(crate) fn note_layout_busy(&mut self, cx: &mut Context<Self>) {
        let busy = self.editor_busy(cx) || self.agent_list.read(cx).asking_permission(cx);
        let layout = if busy {
            LayoutWindow::Busy
        } else {
            LayoutWindow::Free
        };
        if self.shared.read(cx).layout_window != layout {
            self.shared
                .update(cx, |shared, _| shared.layout_window = layout);
        }
    }

    fn start_workers(&mut self, cx: &mut App) {
        match Workers::new(WORKER_THREADS, WORKER_QUEUE) {
            Ok(workers) => self.shared.as_mut(cx).workers = Some(workers),
            Err(error) => {
                tracing::error!(%error, "IO workers failed");
                self.fail(NO_WORKERS, cx);
            }
        }
    }

    fn start_test_driver(&mut self, cx: &mut App) {
        #[cfg(feature = "agent-fixture")]
        if let Some(path) = std::env::var_os("ORIN_TEST_AGENT")
            .map(std::path::PathBuf::from)
            .filter(|path| path.is_absolute())
        {
            let engines = test_engines();
            self.agent_list
                .update(cx, |list, _| list.set_test_agent(path, engines));
        }
        match Driver::new() {
            Ok(driver) => self.driver = Some(driver),
            Err(error) => {
                tracing::error!(%error, "UI driver failed");
                self.fail(NO_DRIVER, cx);
            }
        }
    }

    /// The update bar asks to restart into a new version, now or once agents are idle.
    pub(super) fn update_bar_event(
        &mut self,
        event: &UpdateBarEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            // Restarting now would cut off an agent mid-turn; the banner offers Restart now.
            UpdateBarEvent::Installed if self.agent_list.read(cx).busy(cx) => {
                tracing::info!(target: "orin::update", "Update installed; restart waits for busy agents");
            }
            UpdateBarEvent::Installed => self.update_bar.update(cx, UpdateBar::restart_into_update),
            UpdateBarEvent::RestartRequested => {
                self.begin_shutdown("restart into update", window, cx)
            }
        }
    }

    /// Closing the window starts an orderly shutdown instead of closing it at once.
    fn shut_down_on_close(window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            if let Err(error) = view.update(cx, |view, cx| {
                view.begin_shutdown("window closed", window, cx)
            }) {
                tracing::warn!(%error, "Workspace already closed");
                tracing::info!(target: "orin::exit", reason = "window closed", "Orin is quitting");
                cx.quit();
            }
            false
        });
    }
}

/// The engines the test fixture speaks for, named by id in `ORIN_TEST_ENGINES` (comma-separated);
/// Claude alone when unset.
#[cfg(feature = "agent-fixture")]
fn test_engines() -> Vec<Provider> {
    let named = std::env::var("ORIN_TEST_ENGINES").unwrap_or_default();
    let engines: Vec<Provider> = named
        .split(',')
        .filter_map(|id| Provider::from_id(id.trim()))
        .collect();
    if engines.is_empty() {
        vec![Provider::Claude]
    } else {
        engines
    }
}

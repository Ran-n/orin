// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:46.808261
//+ Revised: 	2026/11/24 07:52:03.387142
// -----------------------------------------------------------------------------

//! Building the workspace for a new window and starting what runs beside it.

use super::{SettingsFile, Startup, Workspace, assembly::AgentSetup};
mod parts;

use crate::{
    driver::Driver,
    shared::SharedAccess,
    theme,
    update_actions::{UpdateBar, UpdateBarEvent, next_check_delay, now},
};
use gpui::{App, Context, Window};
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
        let mut workspace = Self::idle(startup, window, cx);
        workspace.initialize(window, cx);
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
        let delay = next_check_delay(self.settings(cx).updates.last_check, now());
        self.update_bar
            .update(cx, |bar, cx| bar.schedule_update_check(delay, cx));
        Self::shut_down_on_close(window, cx);
        Self::shut_down_on_session_end(window, cx);
        Self::start_ticking(window, cx);
        self.warm_grammars(window, cx);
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
            self.agent_list
                .update(cx, |list, _| list.set_test_agent(path));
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

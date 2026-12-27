/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:42.701798
+ Revised: 	2026/12/27 11:27:26.318090
*/

//! Starting the application: settings, the shortcuts (defaults with the user's changes), and
//! the one window.

mod failure;

pub use failure::StartFailure;

use super::{
    assets, keymap, providers, test_window,
    test_window::Runner,
    update_tidy,
    window_opening::{Opening, settle, takes_focus, window_options},
    workspace::{Startup, Workspace, unread_at_start},
};
use crate::{options::LaunchOptions, placement::Placement};
use gpui::{App, AppContext, Application};
use orin_agents::ModelCache;
use orin_i18n::Language;
use orin_process::{
    ended::{Waited, wait_for_end},
    launch::{Discovery, tool_path},
};
use orin_settings::{SettingsStore, WorkspaceSettings};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

const TITLE: &str = "Orin";
/// How long the Orin this one replaces is waited for: a quit takes at most 5 seconds.
const REPLACED_LIMIT: Duration = Duration::from_secs(6);

pub fn run(options: LaunchOptions) -> Result<(), StartFailure> {
    let startup = prepare(options)?;
    let failure = Arc::new(Mutex::new(None));
    run_application(startup, failure.clone());
    let failed = failure
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .take();
    failed.map_or(Ok(()), Err)
}

/// Everything resolved before GPUI starts: settings, the tools and the agents found on them.
fn prepare(options: LaunchOptions) -> Result<Startup, StartFailure> {
    // From the first moment: the window then stops and saves as soon as it is there.
    #[cfg(unix)]
    if let Err(error) = orin_process::quit_signal::watch() {
        tracing::error!(target: "orin::exit", %error, "Signals to quit are not watched");
    }
    // Until the settings say otherwise. A test's run stays in English, whatever its computer speaks.
    if !options.test_driver {
        orin_i18n::set_current(Language::of_system());
    }
    if let Some(replaced) = options.after {
        wait_for_replaced(replaced);
    }
    let store = settings_store(&options)?;
    let loaded = load_settings(&store);
    let settings = loaded.settings;
    if let Some(chosen) = settings.language {
        orin_i18n::set_current(chosen);
    }
    let models = load_model_cache(&store);
    update_tidy::tidy_after_updates();
    sweep_image_leftovers();
    let discovery = if options.test_driver {
        Discovery::Skipped
    } else {
        Discovery::Installations
    };
    let tools = tool_path(&settings.tool_directories, discovery);
    let providers = providers::probe_all_in(tools.as_deref());
    set_up_windows(test_window::Runner::from(options.test_driver));
    Ok(Startup {
        options,
        store,
        settings,
        providers,
        models,
        writable: loaded.unread.is_none(),
        newer_data: loaded.newer_data,
        error: loaded.unread,
    })
}

/// Settle how windows behave before GPUI creates the first one on this thread, so a test's is never seen.
fn set_up_windows(runner: test_window::Runner) {
    #[cfg(target_os = "macos")]
    if let Err(error) = crate::mac_window::know_the_screen_from_the_start() {
        tracing::error!(target: "orin::startup", %error, "Windows may be drawn at the wrong scale");
    }
    test_window::hide_if_asked(runner);
}

/// The models each engine offered when last read, for the model picker. Unreadable, it is logged
/// and the picker starts from what this run reads.
fn load_model_cache(store: &SettingsStore) -> ModelCache {
    let path = ModelCache::path_beside(store.path());
    ModelCache::load(&path).unwrap_or_else(|error| {
        tracing::error!(target: "orin::startup", error = format!("{error:#}"), path = %path.display(), "Model cache could not be read");
        ModelCache::default()
    })
}

/// Wait for the Orin this one replaces, which may still be writing its last save of the settings:
/// they are read once it can't any more. One that doesn't end in time holds up nothing else.
fn wait_for_replaced(process: u32) {
    match wait_for_end(process, REPLACED_LIMIT) {
        Ok(Waited::Ended) => {
            tracing::info!(target: "orin::startup", process, "The replaced Orin has ended");
        }
        Ok(Waited::StillRunning) => {
            tracing::warn!(target: "orin::startup", process, "The replaced Orin still runs; its last changes may be missing");
        }
        Err(error) => {
            tracing::warn!(target: "orin::startup", process, %error, "The replaced Orin could not be waited for");
        }
    }
}

/// Delete the folders of sent images that an Orin which crashed left, on a thread of its own so
/// the start doesn't wait for it.
fn sweep_image_leftovers() {
    let spawned = std::thread::Builder::new()
        .name("orin-image-sweep".into())
        .spawn(|| {
            if let Err(error) = orin_agents::image_store::sweep_leftovers() {
                tracing::warn!(target: "orin::startup", %error, "Image folders of an earlier Orin could not be looked for");
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(target: "orin::startup", %error, "The sweep of earlier image folders could not start");
    }
}

/// Runs the GPUI application; a window that cannot open records its message in `failure`.
fn run_application(startup: Startup, failure: Arc<Mutex<Option<StartFailure>>>) {
    Application::new()
        .with_assets(assets::Assets)
        .run(move |cx: &mut App| {
            keymap::apply(&startup.settings.keymap, cx);
            if let Err(failed) = open_window(startup, cx) {
                tracing::info!(target: "orin::exit", reason = "startup failure", "Orin is quitting");
                *failure.lock().unwrap_or_else(|poison| poison.into_inner()) = Some(failed);
                cx.quit();
            }
        });
}

/// The settings file named on the command line, or the one in the configuration folder.
fn settings_store(options: &LaunchOptions) -> Result<SettingsStore, StartFailure> {
    match options.settings.clone() {
        Some(path) => Ok(SettingsStore::new(path)),
        None => SettingsStore::default_path()
            .map(SettingsStore::new)
            .map_err(|_| StartFailure::NoConfigFolder),
    }
}

/// The settings a run starts with.
#[derive(Default)]
struct LoadedSettings {
    settings: WorkspaceSettings,
    /// Why the file couldn't be read: these are then the defaults, and saving is turned off, so a
    /// damaged file is never written over.
    unread: Option<String>,
    /// The file is a newer Orin's.
    newer_data: bool,
}

/// The saved settings, or the defaults with a message when the file can't be read.
fn load_settings(store: &SettingsStore) -> LoadedSettings {
    let loaded = std::thread::scope(|scope| scope.spawn(|| store.load()).join());
    match loaded {
        Ok(Ok(settings)) => LoadedSettings {
            settings,
            ..Default::default()
        },
        Ok(Err(error)) => {
            tracing::error!(target: "orin::settings", %error, "Saved workspace could not be restored");
            LoadedSettings {
                unread: Some(unread_at_start(&error)),
                newer_data: error.from_newer(),
                ..Default::default()
            }
        }
        // The panic hook has logged why.
        Err(_) => LoadedSettings {
            unread: Some(crate::texts::settings_file::start_panicked().into()),
            ..Default::default()
        },
    }
}

fn open_window(startup: Startup, cx: &mut App) -> Result<(), StartFailure> {
    let runner = Runner::from(startup.options.test_driver);
    let placement = Placement::of(&startup.settings);
    let options = window_options(
        Opening {
            placement,
            title: TITLE,
            runner,
        },
        cx,
    );
    let opened = cx.open_window(options, move |window, cx| {
        settle(placement, window, cx);
        cx.new(|cx| Workspace::new(startup, window, cx))
    });
    if let Err(error) = opened {
        tracing::error!(target: "orin::desktop", %error, "Window creation failed");
        return Err(StartFailure::NoWindow);
    }
    if takes_focus(runner) {
        cx.activate(true);
    }
    Ok(())
}

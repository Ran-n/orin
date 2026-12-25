/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:42.701798
+ Revised: 	2026/12/24 23:02:33.131536
*/

//! Starting the application: settings, the shortcuts (defaults with the user's changes), and
//! the one window.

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
const NO_CONFIG_FOLDER: &str =
    "Orin could not locate your configuration folder. Use --settings FILE.";
const SETTINGS_UNREADABLE: &str = "Reading the settings file failed. It is kept as it is; changes will not be saved until it can be read.";
const NO_WINDOW: &str =
    "Orin could not open its window. Check your graphics driver and display session.";

pub fn run(options: LaunchOptions) -> Result<(), String> {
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
fn prepare(options: LaunchOptions) -> Result<Startup, String> {
    // From the first moment: the window then stops and saves as soon as it is there.
    #[cfg(unix)]
    if let Err(error) = orin_process::quit_signal::watch() {
        tracing::error!(target: "orin::exit", %error, "Signals to quit are not watched");
    }
    if let Some(replaced) = options.after {
        wait_for_replaced(replaced);
    }
    let store = settings_store(&options)?;
    let (settings, error, writable) = load_settings(&store);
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
    // Before GPUI creates its first window on this thread, so the window is never seen.
    test_window::hide_if_asked(test_window::Runner::from(options.test_driver));
    Ok(Startup {
        options,
        store,
        settings,
        providers,
        models,
        error,
        writable,
    })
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
fn run_application(startup: Startup, failure: Arc<Mutex<Option<String>>>) {
    Application::new()
        .with_assets(assets::Assets)
        .run(move |cx: &mut App| {
            keymap::apply(&startup.settings.keymap, cx);
            if let Err(message) = open_window(startup, cx) {
                tracing::info!(target: "orin::exit", reason = "startup failure", "Orin is quitting");
                *failure.lock().unwrap_or_else(|poison| poison.into_inner()) = Some(message);
                cx.quit();
            }
        });
}

/// The settings file named on the command line, or the one in the configuration folder.
fn settings_store(options: &LaunchOptions) -> Result<SettingsStore, String> {
    match options.settings.clone() {
        Some(path) => Ok(SettingsStore::new(path)),
        None => SettingsStore::default_path()
            .map(SettingsStore::new)
            .map_err(|_| NO_CONFIG_FOLDER.to_owned()),
    }
}

/// The saved settings, or the defaults with a message and saving turned off when the file
/// can't be read, so a damaged file is never written over.
fn load_settings(store: &SettingsStore) -> (WorkspaceSettings, Option<String>, bool) {
    let loaded = std::thread::scope(|scope| scope.spawn(|| store.load()).join());
    match loaded {
        Ok(Ok(settings)) => (settings, None, true),
        Ok(Err(error)) => {
            tracing::error!(target: "orin::settings", %error, "Saved workspace could not be restored");
            unread_settings(unread_at_start(&error))
        }
        // The panic hook has logged why.
        Err(_) => unread_settings(SETTINGS_UNREADABLE.into()),
    }
}

/// The defaults with `message`, and saving turned off.
fn unread_settings(message: String) -> (WorkspaceSettings, Option<String>, bool) {
    (WorkspaceSettings::default(), Some(message), false)
}

fn open_window(startup: Startup, cx: &mut App) -> Result<(), String> {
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
        return Err(NO_WINDOW.into());
    }
    if takes_focus(runner) {
        cx.activate(true);
    }
    Ok(())
}

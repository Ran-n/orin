// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:42.701798
//+ Revised: 	2026/11/24 13:54:24.788975
// -----------------------------------------------------------------------------

//! Starting the application: settings, the shortcuts (defaults with the user's changes), and
//! the one window.

use super::{
    assets, keymap,
    layout::{OWN_CAPTION, TRAFFIC_LIGHT_X, TRAFFIC_LIGHT_Y},
    providers, test_window, update_tidy,
    workspace::{Startup, Workspace, unread_at_start},
};
use crate::{
    options::LaunchOptions,
    placement::{MIN_HEIGHT, MIN_WIDTH, Placement, display_of},
};
use gpui::{
    App, AppContext, Application, Bounds, DisplayId, TitlebarOptions, Window, WindowBounds,
    WindowOptions, point, px, size,
};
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
const APP_ID: &str = "com.breren.Orin";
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
    if let Some(replaced) = options.after {
        wait_for_replaced(replaced);
    }
    let store = settings_store(&options)?;
    let (settings, error, writable) = load_settings(&store);
    update_tidy::tidy_after_updates();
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
        error,
        writable,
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

/// Where the window opens, given the displays there are now, and on which of them.
fn window_bounds(settings: &WorkspaceSettings, cx: &App) -> (WindowBounds, Option<DisplayId>) {
    let placement = Placement::of(settings);
    let centred = Bounds::centered(None, placement.opening_size(), cx);
    let displays = cx.displays();
    let areas: Vec<_> = displays.iter().map(|display| display.bounds()).collect();
    let opening = placement.opening(centred, &areas);
    let display = display_of(opening.get_bounds(), &areas).map(|index| displays[index].id());
    // Windows takes a place off the primary display only with its display named; elsewhere the
    // place alone decides.
    (opening, display.filter(|_| cfg!(windows)))
}

/// Put the window where it was remembered, which GPUI misses on a display of another scale.
#[cfg(windows)]
fn settle(placement: Placement, window: &Window, cx: &App) {
    use crate::placement::windows::{Spot, settle};
    if let Some(corner) = placement.on_screen() {
        let size = placement.opening_size();
        settle(window, Spot { corner, size }, cx);
    }
}

#[cfg(not(windows))]
fn settle(_placement: Placement, _window: &Window, _cx: &App) {}

fn open_window(startup: Startup, cx: &mut App) -> Result<(), String> {
    let focus = takes_focus(&startup.options);
    let options = window_options(&startup, cx);
    let placement = Placement::of(&startup.settings);
    let opened = cx.open_window(options, move |window, cx| {
        settle(placement, window, cx);
        cx.new(|cx| Workspace::new(startup, window, cx))
    });
    if let Err(error) = opened {
        tracing::error!(target: "orin::desktop", %error, "Window creation failed");
        return Err(NO_WINDOW.into());
    }
    if focus {
        cx.activate(true);
    }
    Ok(())
}

/// Whether the window takes the keyboard: the test driver's must not take it from whoever is at
/// the machine.
fn takes_focus(options: &LaunchOptions) -> bool {
    !options.test_driver
}

fn window_options(startup: &Startup, cx: &App) -> WindowOptions {
    let (bounds, display_id) = window_bounds(&startup.settings, cx);
    WindowOptions {
        window_bounds: Some(bounds),
        display_id,
        window_min_size: Some(size(px(MIN_WIDTH), px(MIN_HEIGHT))),
        // Orin's title bar is the caption on Windows and macOS (`layout/window_controls.rs`).
        titlebar: Some(TitlebarOptions {
            title: Some(TITLE.into()),
            appears_transparent: OWN_CAPTION,
            traffic_light_position: Some(point(px(TRAFFIC_LIGHT_X), px(TRAFFIC_LIGHT_Y))),
        }),
        app_id: Some(APP_ID.into()),
        focus: takes_focus(&startup.options),
        ..Default::default()
    }
}

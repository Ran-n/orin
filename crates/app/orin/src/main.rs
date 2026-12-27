/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:17:18.059360
+ Revised: 	2026/12/27 04:09:31.420764
*/

//! Orin's entry point: restricts where libraries load from, answers `--help` and `--version`, starts
//! the diagnostics, and opens the window. What the options mean is `startup`'s, and the window is `orin-ui-workspace`'s.

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use std::{
    io::{self, Write},
    process::ExitCode,
};

use orin::{
    failure::Failure,
    startup::{BadOption, Options},
};

fn main() -> ExitCode {
    // Before anything can load a library or start a thread.
    let search = orin_process::dll::restrict_library_search();
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    orin::startup::speak_as_the_system(&arguments);
    let options = Options::parse(arguments);
    // Answered before the log is opened: asking for the version leaves no trace.
    if let Some(answer) = options.as_ref().ok().and_then(answer) {
        return answered(&answer);
    }
    if let Err(error) = orin::logging::init() {
        orin::failure::report_no_diagnostics(error);
        return ExitCode::FAILURE;
    }
    report(search);
    let code = match run(options) {
        Ok(()) => 0,
        Err(failure) => {
            tracing::error!(target: "orin::startup", "{}", failure.logged);
            orin::failure::report(&failure.shown);
            1
        }
    };
    lift_starved_threads();
    tracing::info!(target: "orin::exit", code, "Orin exited");
    ExitCode::from(code)
}

/// Let the threads a graphics driver runs at the lowest priority end with the process, rather
/// than 10–30 s later on a busy machine.
fn lift_starved_threads() {
    match orin_process::exit::lift_starved_threads() {
        Ok(lifted) => {
            tracing::debug!(target: "orin::exit", lifted = lifted.lifted, refused = lifted.refused, "Threads lifted for the exit");
        }
        Err(error) => {
            tracing::warn!(target: "orin::exit", %error, "Threads couldn't be lifted for the exit");
        }
    }
}

/// Log whether libraries can only be loaded from Orin's own and the system's folders.
fn report(search: io::Result<()>) {
    match search {
        Ok(()) => tracing::debug!(target: "orin::startup", "Library search restricted"),
        Err(error) => {
            tracing::warn!(target: "orin::startup", %error, "Library search not restricted");
        }
    }
}

/// What `options` only ask Orin to print, if they do.
fn answer(options: &Options) -> Option<String> {
    if options.help {
        return Some(orin::startup::HELP.to_owned());
    }
    options
        .version
        .then(|| format!("Orin {}\n", env!("CARGO_PKG_VERSION")))
}

fn answered(text: &str) -> ExitCode {
    match io::stdout().write_all(text.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr(), "Orin could not write its output: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(options: Result<Options, BadOption>) -> Result<(), Failure> {
    let options = options?;
    orin_ui_workspace::run(orin_ui_workspace::LaunchOptions {
        project: options.project,
        settings: options.settings,
        test_driver: options.test_driver,
        after: options.after,
        chat: options.chat == orin::startup::ChatAtStart::Open,
        log_path: orin::logging::log_path().map(std::path::Path::to_path_buf),
    })
    .map_err(|failed| Failure {
        logged: failed.to_string(),
        shown: failed.sentence().to_owned(),
    })
}

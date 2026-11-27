// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 02:30:19.530808
//+ Revised: 	2026/11/24 07:46:29.951797
// -----------------------------------------------------------------------------

//! Structured diagnostics; terminal input and project contents are never logged.
//!
//! Every line goes to stderr, for terminal runs and the UI tests, and to `orin.log` in the per-user
//! data folder, so a run started from the Start menu or a shortcut still leaves a trace the user
//! can attach to a report. A panic on any thread is logged there before the default handling.

mod file;
mod panic;

use std::{
    env::VarError,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};

use tracing_subscriber::{EnvFilter, Layer, fmt, layer::SubscriberExt, util::SubscriberInitExt};

pub use file::{LOG_FILE_NAME, OpenedLog, ROTATE_AT, open_log};

/// Overrides the folder `orin.log` is written to; the UI tests point it at a scratch folder.
pub const LOG_DIR_VARIABLE: &str = "ORIN_LOG_DIR";

/// Overrides what is logged.
const FILTER_VARIABLE: &str = "ORIN_LOG";
const DEFAULT_FILTER: &str = "orin=info,warn";

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();

type Init = Result<(), Box<dyn std::error::Error + Send + Sync>>;

/// Log to stderr and to the log file in the per-user data folder (or `ORIN_LOG_DIR`).
pub fn init() -> Init {
    init_in(log_folder())
}

/// Log to stderr and, when `folder` can hold it, to `orin.log` there. A log file that can't be
/// opened is reported on stderr and never stops the app; neither does a filter that can't be read.
pub fn init_in(folder: Option<PathBuf>) -> Init {
    let (filter, refused_filter) = filter(std::env::var(FILTER_VARIABLE));
    let opened = folder.map(|folder| open_log(&folder));
    let mut unrotated = None;
    let (file_layer, failure) = match opened {
        Some(Ok(opened)) => {
            let _ = LOG_PATH.set(opened.path);
            unrotated = opened.unrotated;
            (Some(json_layer(Mutex::new(opened.file))), None)
        }
        Some(Err(error)) => (None, Some(error.to_string())),
        None => (None, Some("no per-user data folder".to_owned())),
    };
    tracing_subscriber::registry()
        .with(filter)
        .with(json_layer(io::stderr))
        .with(file_layer)
        .try_init()?;
    panic::install();
    report_log_failure(failure);
    report_fallbacks(refused_filter, unrotated);
    Ok(())
}

/// The filter asked for, or the default one and why the one asked for was refused: a typing mistake
/// in a variable must not stop Orin, whose errors a window without a console can't show.
fn filter(asked: Result<String, VarError>) -> (EnvFilter, Option<String>) {
    let refused = match asked.map(EnvFilter::try_new) {
        Ok(Ok(filter)) => return (filter, None),
        Ok(Err(error)) => Some(error.to_string()),
        Err(VarError::NotUnicode(_)) => Some("it is not valid Unicode".to_owned()),
        Err(VarError::NotPresent) => None,
    };
    (EnvFilter::new(DEFAULT_FILTER), refused)
}

/// Says in the log what this run does differently from what was asked of it.
fn report_fallbacks(refused_filter: Option<String>, unrotated: Option<io::Error>) {
    if let Some(reason) = refused_filter {
        tracing::warn!(target: "orin::logging", variable = FILTER_VARIABLE, %reason, "Unreadable log filter; using the default");
    }
    if let Some(error) = unrotated {
        tracing::warn!(target: "orin::logging", %error, "The full log could not be moved aside; adding to it");
    }
}

/// Says on stderr, and in the log that is still open, why this run has no log file.
fn report_log_failure(failure: Option<String>) {
    if let Some(error) = failure {
        let _ = writeln!(io::stderr(), "Orin could not open its log file: {error}");
        tracing::warn!(target: "orin::logging", %error, "No log file this run");
    }
}

/// The file this run logs to, when it has one.
pub fn log_path() -> Option<&'static Path> {
    LOG_PATH.get().map(PathBuf::as_path)
}

fn json_layer<S, W>(writer: W) -> Box<dyn Layer<S> + Send + Sync>
where
    S: tracing::Subscriber + for<'span> tracing_subscriber::registry::LookupSpan<'span>,
    W: for<'writer> fmt::MakeWriter<'writer> + Send + Sync + 'static,
{
    fmt::layer()
        .json()
        .with_writer(writer)
        .with_target(true)
        .with_thread_names(true)
        .boxed()
}

fn log_folder() -> Option<PathBuf> {
    if let Some(folder) = std::env::var_os(LOG_DIR_VARIABLE) {
        return Some(PathBuf::from(folder));
    }
    directories::ProjectDirs::from("com", "Breren", "Orin")
        .map(|dirs| dirs.data_local_dir().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regression_a_filter_that_cannot_be_read_falls_back_to_the_default_one() {
        let (used, refused) = filter(Ok("orin=verbose".into()));
        assert_eq!(
            used.to_string(),
            filter(Err(VarError::NotPresent)).0.to_string()
        );
        assert!(refused.is_some(), "and says so");
        let (_, refused) = filter(Err(VarError::NotUnicode("x".into())));
        assert!(refused.is_some());
    }

    #[test]
    fn unit_a_readable_filter_is_used_and_none_is_the_default() {
        let (used, refused) = filter(Ok("orin=debug".into()));
        assert_eq!((used.to_string().as_str(), refused), ("orin=debug", None));
        assert_eq!(filter(Err(VarError::NotPresent)).1, None);
    }
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 19:42:56.011290
//+ Revised: 	2026/11/24 07:52:03.120241
// -----------------------------------------------------------------------------

//! What the window says when the settings file can't be read or written: a file that is out of
//! reach is the computer's to fix, one whose content is wrong is the user's to repair.

use orin_settings::SettingsError;
use std::path::Path;

/// A save or a read of the settings ended in a defect of Orin's, recorded in its log.
pub(super) const SAVE_PANICKED: &str =
    "Workspace settings could not be saved: something went wrong inside Orin. Retry saving.";
pub(super) const READ_PANICKED: &str =
    "The settings file could not be read: something went wrong inside Orin. Retry saving.";

/// At start: the defaults are used, and the file is left as it is.
pub fn unread_at_start(error: &SettingsError) -> String {
    let problem = problem(error);
    let remedy = match error {
        SettingsError::Io(_) | SettingsError::NoConfigDirectory => "it can be read",
        _ => "it is repaired",
    };
    format!(
        "The settings file {problem}. It is kept as it is; changes will not be saved until {remedy}."
    )
}

/// Retry saving read the file at `path` again, and it is no better.
pub(super) fn still_unread(error: &SettingsError, path: &Path) -> String {
    let (problem, remedy) = (problem(error), remedy(error, path));
    format!("The settings file still {problem}. {remedy}, then retry.")
}

/// The settings could not be written to the file at `path`.
pub(super) fn not_saved(error: &SettingsError, path: &Path) -> String {
    match error {
        SettingsError::Io(_) | SettingsError::NoConfigDirectory => {
            "Workspace settings could not be saved. Check that the settings folder is writable."
                .to_owned()
        }
        // Either this session's settings or what the file holds now.
        SettingsError::Invalid(value) => format!(
            "Workspace settings could not be saved because of a value Orin can't store ({value}). Change it, or repair {}, then retry.",
            path.display()
        ),
        SettingsError::Json(_) | SettingsError::UnsupportedSchema(_) => {
            let (problem, remedy) = (problem(error), remedy(error, path));
            format!(
                "Workspace settings could not be saved: the settings file {problem}. {remedy}, then retry."
            )
        }
    }
}

/// What is wrong, said of the settings file.
fn problem(error: &SettingsError) -> String {
    match error {
        SettingsError::Io(error) => format!("can't be read ({error})"),
        SettingsError::Json(error) => format!("isn't valid JSON ({error})"),
        SettingsError::Invalid(value) => format!("holds a value Orin can't use ({value})"),
        SettingsError::UnsupportedSchema(_) => "was written by another version of Orin".to_owned(),
        SettingsError::NoConfigDirectory => "has no folder to be kept in".to_owned(),
    }
}

fn remedy(error: &SettingsError, path: &Path) -> String {
    let path = path.display();
    match error {
        SettingsError::Io(_) | SettingsError::NoConfigDirectory => {
            format!("Check that Orin may open {path}")
        }
        _ => format!("Repair or delete {path}"),
    }
}

#[cfg(test)]
mod tests {
    use super::{not_saved, still_unread, unread_at_start};
    use orin_settings::SettingsError;
    use std::{io, path::Path};

    fn locked() -> SettingsError {
        SettingsError::Io(io::Error::from(io::ErrorKind::PermissionDenied))
    }

    #[test]
    fn regression_a_wrong_value_is_not_called_an_unreadable_file() {
        let invalid = SettingsError::Invalid("window size");
        let path = Path::new("settings.json");
        let start = unread_at_start(&invalid);
        assert!(
            start.contains("window size") && start.contains("repaired"),
            "{start}"
        );
        assert!(!start.contains("can't be read"), "{start}");
        let again = still_unread(&invalid, path);
        assert!(again.contains("Repair or delete settings.json"), "{again}");
        let save = not_saved(&invalid, path);
        assert!(save.contains("window size"), "{save}");
        assert!(!save.contains("writable"), "the folder is fine: {save}");
    }

    #[test]
    fn unit_a_file_out_of_reach_is_not_called_damaged() {
        let path = Path::new("settings.json");
        for text in [unread_at_start(&locked()), still_unread(&locked(), path)] {
            assert!(text.contains("can't be read"), "{text}");
            assert!(!text.to_lowercase().contains("repair"), "{text}");
        }
        assert!(not_saved(&locked(), path).contains("writable"));
    }

    #[test]
    fn unit_a_newer_file_stops_saving_for_what_it_is() {
        let newer = SettingsError::UnsupportedSchema(99);
        let save = not_saved(&newer, Path::new("settings.json"));
        assert!(save.contains("another version of Orin"), "{save}");
        assert!(!save.contains("writable"), "{save}");
    }
}

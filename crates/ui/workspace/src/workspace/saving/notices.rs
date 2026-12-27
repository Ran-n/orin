/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 19:42:56.011290
+ Revised: 	2026/12/27 04:09:39.554451
*/

//! What the window says when the settings file can't be read or written: a file that is out of
//! reach is the computer's to fix, one whose content is wrong is the user's to repair.

use crate::texts::{saving, settings_file as texts};
use orin_settings::{SettingsError, value_text};
use std::path::Path;

/// At start: the defaults are used, and the file is left as it is.
pub fn unread_at_start(error: &SettingsError) -> String {
    match error {
        SettingsError::Io(error) => texts::start_unreadable(error),
        SettingsError::Json(error) => texts::start_not_json(error),
        SettingsError::Invalid(value) => texts::start_wrong_value(value_text(value)),
        SettingsError::UnsupportedSchema(_) => texts::start_other_version().to_owned(),
        SettingsError::NoConfigDirectory => texts::start_no_folder().to_owned(),
    }
}

/// Retry saving read the file at `path` again, and it is no better.
pub(super) fn still_unread(error: &SettingsError, path: &Path) -> String {
    let path = path.display();
    match error {
        SettingsError::Io(error) => texts::still_unreadable(error, path),
        SettingsError::Json(error) => texts::still_not_json(error, path),
        SettingsError::Invalid(value) => texts::still_wrong_value(value_text(value), path),
        SettingsError::UnsupportedSchema(_) => texts::still_other_version(path),
        SettingsError::NoConfigDirectory => texts::still_no_folder(path),
    }
}

/// The settings could not be written to the file at `path`.
pub(super) fn not_saved(error: &SettingsError, path: &Path) -> String {
    let path = path.display();
    match error {
        SettingsError::Io(_) | SettingsError::NoConfigDirectory => {
            saving::folder_not_writable().to_owned()
        }
        // Either this session's settings or what the file holds now.
        SettingsError::Invalid(value) => saving::value_not_stored(value_text(value), path),
        SettingsError::Json(error) => saving::file_not_json(error, path),
        SettingsError::UnsupportedSchema(_) => saving::file_of_another_version(path),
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

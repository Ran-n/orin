// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:49:43.645306
//+ Revised: 	2026/11/25 19:51:00.258245
// -----------------------------------------------------------------------------

//! Tests of which files an interrupted update left behind are deleted, and which never are.

use super::*;

/// The names left in `folder`, sorted.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn touch(folder: &Path, name: &str) {
    std::fs::write(folder.join(name), "x").unwrap();
}

#[test]
fn unit_clean_leftovers_keeps_other_files() {
    let dir = tempfile::tempdir().unwrap();
    touch(dir.path(), &format!("{PREFIX}abc"));
    touch(dir.path(), &format!("{PREFIX}def"));
    touch(dir.path(), "notes.txt");
    std::fs::create_dir(dir.path().join(format!("{PREFIX}folder"))).unwrap();
    assert_eq!(
        clean_leftovers_older_than(dir.path(), Duration::ZERO).unwrap(),
        2
    );
    assert_eq!(names(dir.path()), ["notes.txt", "orin-update-folder"]);
    assert_eq!(clean_leftovers(&dir.path().join("missing")).unwrap(), 0);
}

#[test]
fn unit_a_download_another_window_may_still_be_making_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let download = dir.path().join(format!("{PREFIX}in-progress"));
    std::fs::write(&download, "half a binary").unwrap();
    // Just created: it could be a second Orin's download, which used to be deleted under it.
    assert_eq!(clean_leftovers(dir.path()).unwrap(), 0);
    assert!(download.exists());
    assert!(
        LEFTOVER_AGE > MAX_DOWNLOAD_TIME,
        "no live download is that old"
    );
    // Once it is old enough to be a crashed run's, it goes.
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(
        clean_leftovers_older_than(dir.path(), Duration::from_millis(20)).unwrap(),
        1
    );
    assert!(!download.exists());
}

#[test]
fn unit_clean_leftovers_reports_an_unreadable_folder() {
    let file = tempfile::NamedTempFile::new().unwrap();
    assert!(
        clean_leftovers(file.path()).is_err(),
        "a file is not a folder"
    );
}

#[test]
fn regression_what_replacing_left_behind_is_deleted_and_nothing_else_is() {
    let dir = tempfile::tempdir().unwrap();
    let letters = "a".repeat(REPLACE_LETTERS);
    for leftover in [
        "orin.orin-update-backup-Ab12Cd.exe".to_owned(),
        format!(".orin.{letters}.__relocated__.exe"),
        format!(".orin.{letters}.__temp__.exe"),
        format!(".orin.{letters}.__selfdelete__.exe"),
        ".orin.__temp__Ab12Cd".to_owned(),
    ] {
        touch(dir.path(), &leftover);
    }
    let mut kept = [
        ".orin.__temp__too-long-a-name".to_owned(),
        ".orin.short.__temp__.exe".to_owned(),
        // Another program's, whose own name merely starts the same.
        format!(".orin2.{letters}.__temp__.exe"),
        "orin.exe".to_owned(),
        "orin.txt".to_owned(),
        "orin2.orin-update-backup-Ab12Cd.exe".to_owned(),
    ];
    for name in &kept {
        touch(dir.path(), name);
    }
    kept.sort();
    let executable = dir.path().join("orin.exe");
    let removed = clean_replacements_in(dir.path(), &executable, Duration::ZERO).unwrap();
    assert_eq!(removed, 5);
    assert_eq!(names(dir.path()), kept);
}

#[test]
fn unit_files_of_an_update_still_running_are_kept() {
    let dir = tempfile::tempdir().unwrap();
    touch(
        dir.path(),
        "orin-of-this-test.orin-update-backup-Ab12Cd.exe",
    );
    let executable = dir.path().join("orin-of-this-test.exe");
    assert_eq!(clean_replacements(&executable).unwrap(), 0);
    assert_eq!(names(dir.path()).len(), 1);
}

/// The text of `script` in the packaging folder.
fn packaging(script: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../packaging")
        .join(script);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

#[test]
fn contract_uninstalling_deletes_what_an_interrupted_update_left() {
    // The uninstallers can't ask the program for these names, and left its files behind.
    let windows = packaging("windows/orin.iss");
    let delete = r#"Type: files; Name: "{app}\"#;
    let mut lines = vec![format!(r#"{delete}orin{BACKUP_MARK}*.exe""#)];
    lines.extend(REPLACE_SUFFIXES.map(|suffix| format!(r#"{delete}.orin.*{suffix}""#)));
    for line in lines {
        assert!(windows.contains(&line), "orin.iss doesn't have {line}");
    }
    let letters = "?".repeat(REPLACE_PREFIX_LETTERS);
    let linux = packaging("linux/install.sh");
    for pattern in [
        format!(r#""$bin_dir"/orin{BACKUP_MARK}{letters}"#),
        format!(r#""$bin_dir"/.orin.{REPLACE_PREFIX}{letters}"#),
    ] {
        assert!(
            linux.contains(&pattern),
            "install.sh doesn't delete {pattern}"
        );
    }
}

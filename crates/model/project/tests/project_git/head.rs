// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 14:53:55.930804
//+ Revised: 	2026/11/26 16:03:00.666301
// -----------------------------------------------------------------------------

//! Changes against the last commit for every file state, and their line counts.

use super::{git, repository};
use orin_project::{LINE_COUNT_BUDGET, LineChange, MAX_FILE_BYTES, NumStat, Project, ProjectError};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn lines(added: usize, removed: usize) -> Option<LineChange> {
    Some(LineChange::Lines { added, removed })
}

#[test]
fn integration_a_modified_file_diffs_against_the_last_commit() {
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    fs::write(directory.path().join("example.rs"), "after\n").unwrap();
    let diff = project.git_diff_head(Path::new("example.rs")).unwrap();
    assert!(
        diff.contains("-before") && diff.contains("+after"),
        "{diff}"
    );
}

#[test]
fn integration_staged_and_unstaged_edits_show_together() {
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    fs::write(directory.path().join("example.rs"), "staged\n").unwrap();
    git(directory.path(), &["add", "--", "example.rs"]);
    fs::write(directory.path().join("example.rs"), "staged\nunstaged\n").unwrap();
    let diff = project.git_diff_head(Path::new("example.rs")).unwrap();
    assert!(
        diff.contains("-before") && diff.contains("+staged") && diff.contains("+unstaged"),
        "{diff}"
    );
    let stats = project
        .git_numstat_head(&[PathBuf::from("example.rs")])
        .unwrap();
    assert_eq!(stats[0].change, lines(2, 1));
}

#[test]
fn integration_a_deleted_file_shows_every_line_removed() {
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    fs::remove_file(directory.path().join("example.rs")).unwrap();
    let diff = project.git_diff_head(Path::new("example.rs")).unwrap();
    assert!(
        diff.contains("deleted file") && diff.contains("-before"),
        "{diff}"
    );
    let stats = project
        .git_numstat_head(&[PathBuf::from("example.rs")])
        .unwrap();
    assert_eq!(stats[0].change, lines(0, 1));
}

#[test]
fn integration_an_untracked_file_counts_every_line_as_added() {
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    fs::create_dir(directory.path().join("src")).unwrap();
    fs::write(directory.path().join("src/new.rs"), "one\ntwo\nthree\n").unwrap();
    let diff = project.git_diff_head(Path::new("src/new.rs")).unwrap();
    assert!(diff.contains("+one\n+two\n+three"), "{diff}");
    let stats = project
        .git_numstat_head(&[PathBuf::from("src/new.rs")])
        .unwrap();
    assert_eq!(stats[0].change, lines(3, 0));
}

#[test]
fn integration_counts_follow_the_given_order_and_mark_files_without_changes() {
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    fs::write(directory.path().join("other.rs"), "x\n").unwrap();
    git(directory.path(), &["add", "--", "other.rs"]);
    git(directory.path(), &["commit", "-m", "other"]);
    fs::write(directory.path().join("other.rs"), "x\ny\n").unwrap();
    let stats = project
        .git_numstat_head(&[PathBuf::from("other.rs"), PathBuf::from("example.rs")])
        .unwrap();
    assert_eq!(
        stats,
        [
            NumStat {
                path: PathBuf::from("other.rs"),
                change: lines(1, 0)
            },
            NumStat {
                path: PathBuf::from("example.rs"),
                change: None
            },
        ]
    );
    assert!(
        project
            .git_diff_head(Path::new("example.rs"))
            .unwrap()
            .is_empty(),
        "no changes left"
    );
    assert!(project.git_numstat_head(&[]).unwrap().is_empty());
}

#[test]
fn integration_binary_files_are_reported_as_binary() {
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    fs::write(
        directory.path().join("image.bin"),
        [0u8, 159, 146, 150, 0, 1],
    )
    .unwrap();
    git(directory.path(), &["add", "--", "image.bin"]);
    git(directory.path(), &["commit", "-m", "binary"]);
    fs::write(directory.path().join("image.bin"), [0u8, 1, 2, 3]).unwrap();
    fs::write(directory.path().join("untracked.bin"), [0u8, 255, 0]).unwrap();
    let stats = project
        .git_numstat_head(&[PathBuf::from("image.bin"), PathBuf::from("untracked.bin")])
        .unwrap();
    assert_eq!(stats[0].change, Some(LineChange::Binary));
    assert_eq!(stats[1].change, Some(LineChange::Binary));
}

#[test]
fn regression_a_new_text_file_too_large_to_open_still_has_its_lines_counted() {
    // Anything over the 1 MiB an editor opens was called binary.
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    let line = "a line of text\n";
    let count = MAX_FILE_BYTES / line.len() + 10;
    fs::write(
        directory.path().join("large.log"),
        line.repeat(count) + "last",
    )
    .unwrap();
    let stats = project
        .git_numstat_head(&[PathBuf::from("large.log")])
        .unwrap();
    assert_eq!(stats[0].change, lines(count + 1, 0));
}

#[test]
fn regression_new_files_past_the_count_budget_are_left_uncounted() {
    // Each refresh read every new file whole, however many gigabytes they held.
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    fs::write(directory.path().join("small.txt"), "one\ntwo\n").unwrap();
    let mut huge = fs::File::create(directory.path().join("huge.log")).unwrap();
    // Text where Git looks for a NUL, so it isn't binary; the rest is left sparse.
    huge.write_all(&[b'a'; 8000]).unwrap();
    huge.set_len(LINE_COUNT_BUDGET + 1).unwrap();
    drop(huge);
    let stats = project
        .git_numstat_head(&[PathBuf::from("small.txt"), PathBuf::from("huge.log")])
        .unwrap();
    assert_eq!(stats[0].change, lines(2, 0));
    assert_eq!(stats[1].change, Some(LineChange::Uncounted));
}

#[test]
fn regression_a_new_text_file_in_another_encoding_has_its_lines_counted() {
    // Git counts it, but Orin called anything that wasn't UTF-8 binary, and only under 1 MiB.
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    fs::write(directory.path().join("latin.txt"), b"caf\xe9\nna\xefve\n").unwrap();
    let stats = project
        .git_numstat_head(&[PathBuf::from("latin.txt")])
        .unwrap();
    assert_eq!(stats[0].change, lines(2, 0));
}

/// Checks that everything in a new repository made by `init` shows as added.
fn compares_with_nothing(init: &[&str]) {
    let directory = tempfile::TempDir::new().unwrap();
    git(directory.path(), init);
    fs::write(directory.path().join("first.rs"), "a\nb\n").unwrap();
    git(directory.path(), &["add", "--", "first.rs"]);
    let project = Project::open(directory.path()).unwrap();
    let stats = project
        .git_numstat_head(&[PathBuf::from("first.rs")])
        .unwrap();
    assert_eq!(stats[0].change, lines(2, 0));
    assert!(
        project
            .git_diff_head(Path::new("first.rs"))
            .unwrap()
            .contains("+a\n+b")
    );
}

#[test]
fn integration_a_repository_without_commits_compares_with_nothing() {
    compares_with_nothing(&["init"]);
}

#[test]
fn regression_a_sha256_repository_without_commits_compares_with_nothing() {
    // It was compared with the empty tree's SHA-1 name, which such a repository doesn't know.
    compares_with_nothing(&["init", "--object-format=sha256"]);
}

#[test]
fn regression_a_path_outside_the_project_is_refused() {
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    for path in ["../outside.rs", "/etc/passwd"] {
        let refused = project.git_numstat_head(&[PathBuf::from(path)]);
        assert!(
            matches!(
                refused,
                Err(ProjectError::InvalidPath | ProjectError::OutsideRoot)
            ),
            "{path}: {refused:?}"
        );
        assert!(project.git_diff_head(Path::new(path)).is_err(), "{path}");
    }
}

#[test]
fn integration_the_diff_is_what_git_diff_head_prints() {
    let directory = repository();
    let project = Project::open(directory.path()).unwrap();
    fs::write(directory.path().join("example.rs"), "before\nadded\n").unwrap();
    let output = std::process::Command::new("git")
        .current_dir(directory.path())
        .args(["diff", "--no-renames", "HEAD", "--", "example.rs"])
        .output()
        .unwrap();
    let expected = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        project.git_diff_head(Path::new("example.rs")).unwrap(),
        expected
    );
}

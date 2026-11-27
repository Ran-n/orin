// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:47.633709
//+ Revised: 	2026/11/24 04:30:06.594123
// -----------------------------------------------------------------------------

//! Reading `git status` output: branches, badges, ignored and staged paths.

use super::status::branch_name;
use super::*;
use std::collections::BTreeSet;
use std::path::PathBuf;

#[test]
fn unit_folder_status_reads_only_its_own_descendants() {
    // Siblings that share a prefix (`src-old`, `src.bak`, `srcs`) must not leak into `src`.
    let mut status = GitStatus::default();
    for (path, file) in [
        ("src", FileStatus::Conflict),
        ("src-old/a.rs", FileStatus::Conflict),
        ("src.bak", FileStatus::Conflict),
        ("srcs/b.rs", FileStatus::Conflict),
        ("src/deep/c.rs", FileStatus::Added),
        ("src/d.rs", FileStatus::Modified),
        ("a/src/e.rs", FileStatus::Deleted),
    ] {
        status.files.insert(PathBuf::from(path), file);
    }
    let scan = |folder: &Path| {
        status
            .files
            .iter()
            .filter(|(path, _)| path.starts_with(folder) && path.as_path() != folder)
            .map(|(_, status)| *status)
            .max()
    };
    for folder in [
        "", "src", "src/deep", "src-old", "srcs", "a", "a/src", "missing",
    ] {
        let folder = Path::new(folder);
        assert_eq!(status.folder(folder), scan(folder), "{}", folder.display());
    }
    assert_eq!(status.folder(Path::new("src")), Some(FileStatus::Added));
}

#[test]
fn unit_porcelain_output_becomes_badges_and_a_branch() {
    let output = "## main...origin/main [ahead 1]\0 M src/main.rs\0M  staged.rs\0A  new.rs\0?? notes.md\0 D gone.rs\0R  renamed.rs\0old.rs\0UU both.rs\0?? sub/deep/file.txt\0";
    let status = GitStatus::parse(output, "");
    assert_eq!(status.branch.as_deref(), Some("main"));
    let get = |path: &str| status.files.get(Path::new(path)).copied();
    assert_eq!(get("src/main.rs"), Some(FileStatus::Modified));
    assert_eq!(get("staged.rs"), Some(FileStatus::Modified));
    assert_eq!(get("new.rs"), Some(FileStatus::Added));
    assert_eq!(get("notes.md"), Some(FileStatus::Untracked));
    assert_eq!(get("gone.rs"), Some(FileStatus::Deleted));
    assert_eq!(get("renamed.rs"), Some(FileStatus::Renamed));
    assert_eq!(
        get("old.rs"),
        None,
        "a rename's source is not a separate entry"
    );
    assert_eq!(get("both.rs"), Some(FileStatus::Conflict));
    assert_eq!(status.folder(Path::new("sub")), Some(FileStatus::Untracked));
    assert_eq!(status.folder(Path::new("src")), Some(FileStatus::Modified));
    assert_eq!(status.folder(Path::new("docs")), None);
    assert_eq!(FileStatus::Untracked.letter(), "U");
    assert_eq!(FileStatus::Conflict.letter(), "!");
}

#[test]
fn unit_branch_headers_and_a_project_inside_the_repository() {
    assert_eq!(
        branch_name("No commits yet on main").as_deref(),
        Some("main")
    );
    assert_eq!(branch_name("feature/x").as_deref(), Some("feature/x"));
    assert_eq!(branch_name("HEAD (no branch)"), None);
    let output = "## dev\0 M app/src/lib.rs\0 M other/readme.md\0";
    let status = GitStatus::parse(output, "app/");
    assert_eq!(status.files.len(), 1);
    assert!(status.files.contains_key(Path::new("src/lib.rs")));
}

#[test]
fn unit_ignored_entries_are_kept_apart_from_changes() {
    let status = GitStatus::parse("## main\0!! target/\0!! .env\0 M src/main.rs\0", "");
    assert_eq!(
        status.ignored,
        BTreeSet::from([PathBuf::from("target"), PathBuf::from(".env")])
    );
    assert_eq!(status.files.len(), 1);
    assert!(status.files.contains_key(Path::new("src/main.rs")));
    assert_eq!(status.folder(Path::new("target")), None);
    assert_eq!(status.folder(Path::new("")), Some(FileStatus::Modified));
}

#[test]
fn unit_paths_inside_an_ignored_folder_are_ignored() {
    let status = GitStatus::parse("## main\0!! target/\0!! .env\0", "");
    for path in ["target", "target/debug/app.bin", ".env"] {
        assert!(status.is_ignored(Path::new(path)), "{path}");
    }
    for path in ["src", "targets", "src/target.rs"] {
        assert!(!status.is_ignored(Path::new(path)), "{path}");
    }
    assert!(!GitStatus::default().is_ignored(Path::new("target")));
}

#[test]
fn unit_ignored_entries_outside_the_project_prefix_are_dropped() {
    let status = GitStatus::parse("## main\0!! other/target/\0!! app/target/\0", "app/");
    assert_eq!(status.ignored, BTreeSet::from([PathBuf::from("target")]));
}

#[test]
fn unit_staged_and_unstaged_sides_are_listed_apart() {
    let output = "## main\0M  staged.rs\0 M edited.rs\0MM both.rs\0?? new.rs\0A  added.rs\0R  new_name.rs\0old_name.rs\0";
    let status = GitStatus::parse(output, "");
    let names = |set: &std::collections::BTreeSet<PathBuf>| {
        set.iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names(&status.staged),
        ["added.rs", "both.rs", "new_name.rs", "staged.rs"]
    );
    assert_eq!(names(&status.unstaged), ["both.rs", "edited.rs", "new.rs"]);
}

/// A folder removed when the test ends, even when it fails.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Write a stand-in `git` into `folder`, runnable where the platform needs it to be.
fn fake_git(folder: &Path) -> PathBuf {
    std::fs::create_dir_all(folder).unwrap();
    let program = folder.join(if cfg!(windows) { "git.exe" } else { "git" });
    std::fs::write(&program, "").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    program
}

#[test]
fn regression_git_is_never_taken_from_a_relative_search_folder() {
    // The relative folder is read from the test's working folder, and holds a stand-in Git.
    let relative = Scratch(PathBuf::from("relative-git-search"));
    let planted = fake_git(&relative.0);
    let absolute = tempfile::tempdir().unwrap();
    let real = fake_git(absolute.path());
    let search = std::env::join_paths([relative.0.clone(), absolute.path().to_owned()]).unwrap();
    assert_eq!(locate_git(Some(&search)), Some(real));
    let only_relative = std::env::join_paths([relative.0.clone()]).unwrap();
    assert_eq!(locate_git(Some(&only_relative)), None);
    assert!(planted.exists(), "the planted program was left alone");
}

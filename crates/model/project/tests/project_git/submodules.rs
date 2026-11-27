// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 13:58:29.808704
//+ Revised: 	2026/11/25 19:50:54.919400
// -----------------------------------------------------------------------------

//! A submodule's files belong to its own repository: nothing it names runs, and they are never
//! shown as new.

use super::{filters::ran, *};
use orin_project::LineChange;
use std::path::PathBuf;

/// Commit `inner` as the submodule `module` of the repository at `root`.
pub(super) fn add_submodule(root: &Path, inner: &TempDir) {
    let url = inner.path().to_string_lossy().replace('\\', "/");
    git(
        root,
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            &url,
            "module",
        ],
    );
    git(root, &["commit", "-m", "module"]);
}

/// A repository with a submodule, at `module`.
fn with_submodule() -> TempDir {
    let outer = repository();
    add_submodule(outer.path(), &repository());
    outer
}

/// A repository that shows its submodules' diffs, with one moved to another commit whose own
/// config names a diff program that leaves a file behind when it runs.
fn with_program_in_submodule() -> TempDir {
    let outer = with_submodule();
    let module = outer.path().join("module");
    fs::write(module.join("example.rs"), "after\n").unwrap();
    git(&module, &["commit", "-a", "-m", "moved"]);
    git(outer.path(), &["config", "diff.submodule", "diff"]);
    let program = "echo ran > ran-external; true";
    git(&module, &["config", "diff.external", program]);
    outer
}

#[test]
fn contract_the_submodules_diff_program_would_run_without_the_override() {
    let outer = with_program_in_submodule();
    git(outer.path(), &["diff", "--no-ext-diff", "--", "module"]);
    assert_eq!(ran(&outer.path().join("module")), ["ran-external"]);
}

#[test]
fn regression_the_diff_program_of_a_submodule_never_runs() {
    // `diff.submodule=diff` runs a nested diff that `--no-ext-diff` doesn't reach.
    let outer = with_program_in_submodule();
    let module = Path::new("module");
    let project = Project::open(outer.path()).unwrap();
    let mut diffs = vec![
        project.git_diff(module, DiffChanges::Unstaged).unwrap(),
        project.git_diff_head(module).unwrap(),
    ];
    git(outer.path(), &["add", "--", "module"]);
    diffs.push(project.git_diff(module, DiffChanges::Staged).unwrap());
    project.git_numstat_head(&[module.to_owned()]).unwrap();
    assert!(ran(&outer.path().join("module")).is_empty());
    for diff in diffs {
        assert!(diff.contains("+Subproject commit"), "{diff}");
    }
}

#[test]
fn regression_a_changed_file_in_a_submodule_is_not_shown_as_new() {
    // The project's repository doesn't list it, so it was taken for a file Git doesn't track yet:
    // a one-line edit showed as the whole file added.
    let outer = with_submodule();
    let file = Path::new("module/example.rs");
    fs::write(outer.path().join(file), "after\n").unwrap();
    let project = Project::open(outer.path()).unwrap();
    let counted = project.git_numstat_head(&[file.to_owned()]).unwrap();
    assert_eq!(counted[0].change, None);
    let diff = project.git_diff_head(file);
    assert!(matches!(diff, Err(ProjectError::Submodule)), "{diff:?}");
}

#[test]
fn integration_a_file_in_a_repository_that_is_no_submodule_is_new() {
    let outer = repository();
    let nested = outer.path().join("nested");
    fs::create_dir(&nested).unwrap();
    git(&nested, &["init"]);
    fs::write(nested.join("new.rs"), "one\n").unwrap();
    let project = Project::open(outer.path()).unwrap();
    let counted = project
        .git_numstat_head(&[PathBuf::from("nested/new.rs")])
        .unwrap();
    let added = LineChange::Lines {
        added: 1,
        removed: 0,
    };
    assert_eq!(counted[0].change, Some(added));
}

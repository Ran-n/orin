// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:17:23.289038
//+ Revised: 	2026/11/25 19:50:54.752264
// -----------------------------------------------------------------------------

//! Reading a repository never runs a program its own config names.

use super::{submodules::add_submodule, *};

/// Commits `*.txt` files under the filter `name`, then names commands for it that each leave a
/// file behind when they run, and changes `one.txt`.
fn repository_with_filter(name: &str, commands: &[(&str, &str)]) -> TempDir {
    let repository = repository();
    let root = repository.path();
    fs::write(
        root.join(".gitattributes"),
        format!("*.txt filter={name}\n"),
    )
    .unwrap();
    fs::write(root.join("one.txt"), "before\n").unwrap();
    git(root, &["add", "--", "."]);
    git(root, &["commit", "-m", "filtered"]);
    for (key, command) in commands {
        git(
            root,
            &[
                "config",
                "--local",
                &format!("filter.{name}.{key}"),
                command,
            ],
        );
    }
    fs::write(root.join("one.txt"), "after\n").unwrap();
    repository
}

const COMMANDS: [(&str, &str); 4] = [
    ("clean", "echo ran > ran-clean; cat"),
    ("smudge", "echo ran > ran-smudge; cat"),
    ("process", "echo ran > ran-process"),
    ("required", "true"),
];

pub(super) fn ran(root: &Path) -> Vec<String> {
    fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("ran-"))
        .collect()
}

/// Read the project every way Orin does.
fn read_everything(project: &Project) {
    let file = Path::new("one.txt");
    let status = project.git_status().unwrap().unwrap();
    assert_eq!(status.files.get(file), Some(&FileStatus::Modified));
    for diff in [
        project.git_diff(file, DiffChanges::Unstaged).unwrap(),
        project.git_diff_head(file).unwrap(),
    ] {
        assert!(diff.contains("-before\n+after"), "{diff}");
    }
    project.git_diff(file, DiffChanges::Staged).unwrap();
    let counted = project.git_numstat_head(&[file.to_owned()]).unwrap();
    assert!(counted[0].change.is_some());
}

#[test]
fn regression_filters_from_the_repositorys_config_never_run() {
    // `=` and `.` in a name must not let it pass for another, nor need a shell to quote.
    for name in ["evil", "a=b", "a.b=c.d", "-c"] {
        let repository = repository_with_filter(name, &COMMANDS);
        let root = repository.path();
        read_everything(&Project::open(root).unwrap());
        assert!(ran(root).is_empty(), "{name}: {:?}", ran(root));
    }
}

#[test]
fn regression_a_filter_included_from_another_file_never_runs() {
    let repository = repository_with_filter("evil", &[]);
    let root = repository.path();
    fs::write(
        root.join("more.config"),
        "[filter \"evil\"]\n\tclean = \"echo ran > ran-clean; cat\"\n\trequired = true\n",
    )
    .unwrap();
    git(
        root,
        &["config", "--local", "include.path", "../more.config"],
    );
    read_everything(&Project::open(root).unwrap());
    assert!(ran(root).is_empty());
}

#[test]
fn contract_the_filter_under_test_would_run_without_the_override() {
    let repository = repository_with_filter("evil", &COMMANDS[..1]);
    let root = repository.path();
    git(root, &["diff", "--", "one.txt"]);
    assert_eq!(ran(root), ["ran-clean"]);
}

#[test]
fn regression_hooks_of_the_repository_never_run() {
    let repository = repository_with_filter("none", &[]);
    let root = repository.path();
    let hook = root.join(".git/hooks/post-index-change");
    fs::create_dir_all(hook.parent().unwrap()).unwrap();
    fs::write(&hook, "#!/bin/sh\necho ran > ran-hook\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    }
    // Same content with a new timestamp is what makes a read refresh the index.
    fs::write(root.join("example.rs"), "before\n").unwrap();
    read_everything(&Project::open(root).unwrap());
    assert!(ran(root).is_empty());
}

#[test]
fn integration_a_submodule_is_not_read_inside() {
    let inner = repository_with_filter("evil", &COMMANDS);
    let outer = repository();
    let root = outer.path();
    add_submodule(root, &inner);
    let module = root.join("module");
    for (key, command) in &COMMANDS[..1] {
        git(&module, &["config", &format!("filter.evil.{key}"), command]);
    }
    fs::write(module.join("one.txt"), "changed\n").unwrap();
    let status = Project::open(root).unwrap().git_status().unwrap().unwrap();
    assert!(status.files.is_empty(), "{:?}", status.files);
    assert!(ran(&module).is_empty());
}

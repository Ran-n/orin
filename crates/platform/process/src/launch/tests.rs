// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:47.111209
//+ Revised: 	2026/11/25 19:51:01.600361
// -----------------------------------------------------------------------------

//! Windows launch rules: batch launchers, cmd.exe paths, and verbatim folders.

use super::*;

#[test]
fn integration_batch_launch_preserves_spaces_unicode_and_metacharacters_in_paths() {
    let directory = tempfile::Builder::new()
        .prefix("orin & %PATH% ! 智 spaces-")
        .tempdir()
        .unwrap();
    let launcher = directory.path().join("fixture adapter.cmd");
    std::fs::write(&launcher, "@echo launcher-ok\r\n").unwrap();
    let result = command(&launcher, &[]).unwrap().output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&result.stdout).trim(),
        "launcher-ok"
    );
}

/// The variable that keeps cmd.exe from looking in the current folder first.
const SEARCH_SWITCH: &str = "NoDefaultCurrentDirectoryInExePath";

/// `command` as it runs in an environment that doesn't hold the switch yet; some development
/// shells set it for everything they start, which would hide the fault.
fn without_inherited_switch(mut command: Command) -> Command {
    let own: Vec<(OsString, Option<OsString>)> = command
        .get_envs()
        .map(|(name, value)| (name.to_owned(), value.map(OsStr::to_owned)))
        .collect();
    let inherited = env::vars_os().filter(|(name, _)| !name.eq_ignore_ascii_case(SEARCH_SWITCH));
    command.env_clear().envs(inherited);
    for (name, value) in own {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
    command
}

#[test]
fn regression_a_launcher_never_runs_a_program_from_the_folder_it_starts_in() {
    // An npm launcher calls a bare `node`; cmd.exe looked in the opened project first, so a
    // cloned repository's own `node.cmd` ran without anyone being asked.
    let tools = tempfile::tempdir().unwrap();
    let launcher = tools.path().join("adapter.cmd");
    std::fs::write(&launcher, "@\"orin-probe\"\r\n").unwrap();
    let project = tempfile::tempdir().unwrap();
    std::fs::write(project.path().join("orin-probe.cmd"), "@echo PLANTED\r\n").unwrap();
    let mut command = without_inherited_switch(command(&launcher, &[]).unwrap());
    let output = command.current_dir(project.path()).output().unwrap();
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(!printed.contains("PLANTED"), "{printed}");
}

#[test]
fn unit_a_program_that_is_no_launcher_passes_the_search_switch_to_what_it_starts() {
    // An adapter built as an .exe may start its own launchers through cmd.exe.
    let program = command(Path::new(r"C:\tools\adapter.exe"), &[]).unwrap();
    assert!(
        program
            .get_envs()
            .any(|(name, value)| name == SEARCH_SWITCH && value == Some(OsStr::new("1")))
    );
}

#[test]
fn regression_comspec_with_forward_slashes_uses_backslashes() {
    assert_eq!(
        windows_separators(OsStr::new(r"C:\WINDOWS/System32/cmd.exe")),
        Path::new(r"C:\WINDOWS\System32\cmd.exe")
    );
    assert_eq!(
        windows_separators(OsStr::new("cmd.exe")),
        Path::new("cmd.exe")
    );
}

#[test]
fn unit_native_path_removes_verbatim_drive_and_unc_prefixes() {
    assert_eq!(
        native_path(Path::new(r"\\?\C:\project")),
        Path::new(r"C:\project")
    );
    assert_eq!(
        native_path(Path::new(r"\\?\UNC\server\share\project")),
        Path::new(r"\\server\share\project")
    );
    assert_eq!(native_path(Path::new(r"D:\plain")), Path::new(r"D:\plain"));
}

#[test]
fn regression_shell_starts_in_canonical_project_directory() {
    let directory = tempfile::tempdir().unwrap();
    let canonical = directory.path().canonicalize().unwrap();
    assert!(canonical.to_string_lossy().starts_with(r"\\?\"));
    let output = Command::new(shell_program())
        .args(["/D", "/C", "cd"])
        .current_dir(native_path(&canonical))
        .output()
        .unwrap();
    assert!(output.status.success());
    let reported = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        Path::new(reported.trim()).canonicalize().unwrap(),
        canonical
    );
}

#[test]
fn unit_batch_args_accept_only_static_switches() {
    assert_eq!(batch_args(&["--acp".into()]).unwrap(), "--acp");
    for argument in [
        "&calc",
        "%PATH%",
        "!secret!",
        "with spaces",
        "\"quoted\"",
        "^0",
    ] {
        assert!(batch_args(&[argument.into()]).is_err());
    }
}

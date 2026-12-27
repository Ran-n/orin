/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:38.067068
+ Revised: 	2026/12/27 03:43:36.963985
*/

//! Finding each agent's adapter, or `npx` to fetch it, on a search path.

use super::*;
use crate::Launch;
use std::{
    ffi::{OsStr, OsString},
    fs,
    path::Path,
};

/// A stand-in program named `name` in `directory`; it is never run.
fn stand_in(directory: &Path, name: &str) {
    #[cfg(windows)]
    fs::write(directory.join(format!("{name}.cmd")), "@exit /b 0\r\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let path = directory.join(name);
        fs::write(&path, "#!/bin/sh\n").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn path_of(directory: &Path) -> OsString {
    directory.as_os_str().to_owned()
}

#[test]
fn unit_an_adapter_on_path_is_used_directly() {
    let directory = tempfile::tempdir().unwrap();
    stand_in(directory.path(), "claude-agent-acp");
    stand_in(directory.path(), "npx");
    let status = Provider::Claude.probe_in(Some(&path_of(directory.path())));
    assert!(status.available);
    assert_eq!(status.package, None);
    assert!(
        status
            .executable
            .unwrap()
            .file_stem()
            .is_some_and(|stem| stem == "claude-agent-acp")
    );
}

#[test]
fn unit_without_the_adapter_npx_fetches_its_package() {
    let directory = tempfile::tempdir().unwrap();
    stand_in(directory.path(), "npx");
    for provider in [Provider::Claude, Provider::Codex, Provider::Gemini] {
        let status = provider.probe_in(Some(&path_of(directory.path())));
        assert!(status.available, "{provider:?}");
        assert_eq!(status.package, Some(provider.package()));
        assert!(
            status
                .executable
                .unwrap()
                .file_stem()
                .is_some_and(|stem| stem == "npx")
        );
    }
    let arguments = Provider::Gemini.arguments(Some(Provider::Gemini.package()));
    assert_eq!(
        arguments,
        ["-y", "@google/gemini-cli@0", "--acp"].map(OsString::from)
    );
    assert_eq!(Provider::Codex.arguments(None), Vec::<OsString>::new());
}

#[test]
fn unit_without_node_the_agent_is_unavailable_and_says_why() {
    let directory = tempfile::tempdir().unwrap();
    let status = Provider::Codex.probe_in(Some(&path_of(directory.path())));
    assert!(!status.available);
    assert_eq!(status.executable, None);
    let error = status.error.unwrap().to_string();
    assert!(
        error.contains("codex-acp") && error.contains("Node.js"),
        "{error}"
    );
    assert!(!Provider::Codex.probe_in(None).available);
}

/// `npx` is a `.cmd` launcher on Windows (nvm, nvm4w, the Node installer), so every
/// provider's package arguments must pass the batch filter or no agent can start.
#[cfg(windows)]
#[test]
fn regression_every_npx_adapter_package_passes_the_batch_launcher() {
    for provider in Provider::ALL {
        let arguments = provider.arguments(Some(provider.package()));
        assert!(
            orin_process::launch::batch_args(&arguments).is_ok(),
            "{provider:?}: {arguments:?}"
        );
    }
}

#[test]
fn unit_every_agent_names_its_package_and_a_guide_to_install_it() {
    for provider in Provider::ALL {
        assert!(!provider.label().is_empty(), "{provider:?}");
        assert!(provider.package().contains('@'), "{provider:?}");
        assert!(
            provider.install_hint().starts_with("Install Node.js"),
            "{provider:?}"
        );
        assert!(provider.setup_url().starts_with("https://"), "{provider:?}");
    }
}

#[test]
fn unit_a_launch_with_neither_the_adapter_nor_npx_is_refused_with_the_reason() {
    let empty = tempfile::tempdir().unwrap();
    let refusal = Provider::Gemini
        .command_in(&crate::Launch::on_path(Some(empty.path().as_os_str())))
        .expect_err("nothing on the path can run Gemini");
    assert!(refusal.to_string().contains("is not on PATH"), "{refusal}");
}

#[test]
fn unit_each_engine_is_found_again_by_its_id_and_named_for_its_models() {
    for provider in Provider::ALL {
        assert_eq!(Provider::from_id(provider.id()), Some(provider));
    }
    assert_eq!(
        Provider::from_id("copilot"),
        None,
        "an engine Orin doesn't know"
    );
    let names = Provider::ALL.map(Provider::models_name);
    assert_eq!(names, ["Claude", "ChatGPT", "Gemini"]);
}

#[test]
fn unit_a_stand_in_is_told_which_engine_it_speaks_for() {
    let command = Provider::Gemini
        .stand_in_launched(Path::new("fixture"), &Launch::on_path(None))
        .unwrap();
    let told = command
        .get_envs()
        .find(|(name, _)| *name == OsStr::new(STAND_IN_ENV))
        .and_then(|(_, value)| value);
    assert_eq!(told, Some(OsStr::new("gemini")));
}

#[test]
fn unit_a_stand_in_launch_with_a_missing_wrapper_is_refused() {
    let launch = Launch {
        wrapper: Some("orin-no-such-wrapper".into()),
        ..Launch::default()
    };
    assert!(
        Provider::Claude
            .stand_in_launched(Path::new("fixture"), &launch)
            .is_err()
    );
}

#[test]
fn unit_an_adapter_fetched_by_npx_starts_as_a_download_and_an_installed_one_does_not() {
    let directory = tempfile::tempdir().unwrap();
    stand_in(directory.path(), "npx");
    let launch = Launch::on_path(Some(&path_of(directory.path())));
    let (_, source) = Provider::Claude.command_in(&launch).unwrap();
    assert_eq!(source, AdapterSource::Download);
    stand_in(directory.path(), "claude-agent-acp");
    let (_, source) = Provider::Claude.command_in(&launch).unwrap();
    assert_eq!(source, AdapterSource::Installed);
}

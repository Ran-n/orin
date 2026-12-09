/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/12 15:04:14.375749
+ Revised: 	2026/12/02 16:35:23.218408
*/

//! The command-line options Orin accepts and the ones it refuses.

use orin::startup::{ChatAtStart, Options};
use std::ffi::OsString;

#[test]
fn contract_startup_parses_paths_switches_and_rejects_incomplete_arguments() {
    let parse = |args: &[&str]| Options::parse(args.iter().map(OsString::from));
    let options = parse(&[
        "--project",
        "folder",
        "--settings",
        "workspace.json",
        "--test-driver",
        "--after",
        "4242",
    ])
    .unwrap();
    assert_eq!(options.project.unwrap(), std::path::Path::new("folder"));
    assert_eq!(
        options.settings.unwrap(),
        std::path::Path::new("workspace.json")
    );
    assert!(options.test_driver);
    assert_eq!(options.after, Some(4242));
    for arg in ["--help", "-h"] {
        assert!(parse(&[arg]).unwrap().help);
    }
    for arg in ["--version", "-V"] {
        assert!(parse(&[arg]).unwrap().version);
    }
    for args in [
        vec!["--unknown"],
        vec!["--project"],
        vec!["--settings", ""],
        vec!["--project", "--help"],
        vec!["--test-driver"],
        vec!["--after"],
        vec!["--after", "-1"],
        vec!["--after", "orin"],
    ] {
        assert!(parse(&args).is_err(), "{args:?}");
    }
    assert_eq!(parse(&[]).unwrap(), Options::default());
}

#[test]
fn contract_chat_opens_a_chat_window_with_or_without_a_project() {
    let parse = |args: &[&str]| Options::parse(args.iter().map(OsString::from));
    assert_eq!(parse(&["--chat"]).unwrap().chat, ChatAtStart::Open);
    let both = parse(&["--project", "folder", "--chat"]).unwrap();
    assert_eq!(
        (both.chat, both.project.is_some()),
        (ChatAtStart::Open, true)
    );
    assert_eq!(parse(&[]).unwrap().chat, ChatAtStart::None);
    assert!(orin::startup::HELP.contains("--chat"), "--help names it");
}

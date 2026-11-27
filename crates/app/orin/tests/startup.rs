// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 15:04:14.375749
//+ Revised: 	2026/11/24 11:25:44.689907
// -----------------------------------------------------------------------------

//! The command-line options Orin accepts and the ones it refuses.

use orin::startup::Options;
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

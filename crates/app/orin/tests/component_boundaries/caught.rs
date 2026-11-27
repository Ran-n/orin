// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 09:50:15.781239
//+ Revised: 	2026/11/18 09:50:15.781239
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 09:38:41.183517
//+ Revised: 	2026/11/18 09:38:41.183517
// -----------------------------------------------------------------------------

//! Each dependency rule, fed a tree that breaks it, reports the break.

use super::*;

fn fake(layer: &str, folder: &str, deps: &[&str]) -> Crate {
    Crate {
        layer: layer.to_owned(),
        folder: folder.to_owned(),
        package: expected_package(layer, folder).unwrap(),
        deps: deps.iter().map(|dep| (*dep).to_owned()).collect(),
    }
}

#[test]
fn a_dependency_against_the_direction_is_caught() {
    let fakes = [
        fake("model", "agents", &[]),
        fake("platform", "process", &[]),
        fake("ui", "shared", &[]),
        fake("ui", "editor", &[]),
    ];
    let layers = layers_of(&fakes);
    let broken = [
        fake("model", "editor", &["gpui"]),
        fake("model", "editor", &["orin-ui-shared"]),
        fake("platform", "pty", &["orin-agents"]),
        fake("tools", "release", &["orin-ui-editor"]),
    ];
    for krate in &broken {
        assert!(
            !violations(krate, &layers).is_empty(),
            "{} {:?}",
            krate.package,
            krate.deps
        );
    }
    let allowed = fake("model", "editor", &["orin-agents", "orin-process", "serde"]);
    assert!(violations(&allowed, &layers).is_empty());
}

#[test]
fn a_part_of_the_window_reaching_another_is_caught() {
    let reaching = fake("ui", "agents", &["orin-ui-shared", "orin-ui-editor"]);
    assert!(!ui_violations(&reaching).is_empty());
    let alone = fake("ui", "agents", &["orin-model"]);
    assert!(
        !ui_violations(&alone).is_empty(),
        "a part builds on the shared base"
    );
    let base = fake("ui", "shared", &["orin-ui-editor"]);
    assert!(!ui_violations(&base).is_empty());
    let shell = fake("ui", "workspace", &["orin-ui-shared", "orin-ui-editor"]);
    assert!(ui_violations(&shell).is_empty());
}

#[test]
fn a_crate_named_against_its_folder_or_outside_the_layers_is_caught() {
    let right = fake("ui", "shared", &[]);
    assert!(layout_violations(&[right]).is_empty());
    let misnamed = Crate {
        package: "orin-ui".to_owned(),
        ..fake("ui", "shared", &[])
    };
    assert!(!layout_violations(&[misnamed]).is_empty());
    let stray = Crate {
        layer: "misc".to_owned(),
        folder: "helpers".to_owned(),
        package: "orin-helpers".to_owned(),
        deps: Vec::new(),
    };
    assert!(!layout_violations(&[stray]).is_empty());
}

#[test]
fn a_part_the_shell_does_not_build_is_caught() {
    let complete = [
        fake("ui", "shared", &[]),
        fake("ui", "workspace", &["orin-ui-shared", "orin-ui-editor"]),
        fake("ui", "editor", &["orin-ui-shared"]),
    ];
    assert!(shell_gaps(&complete).is_empty());
    let forgetful = [
        fake("ui", "shared", &[]),
        fake("ui", "workspace", &["orin-ui-shared"]),
        fake("ui", "editor", &["orin-ui-shared"]),
    ];
    assert_eq!(shell_gaps(&forgetful).len(), 1);
    let no_shell = [fake("ui", "editor", &["orin-ui-shared"])];
    assert!(!shell_gaps(&no_shell).is_empty());
}

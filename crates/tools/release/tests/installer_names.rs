// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:02:00.786374
//+ Revised: 	2026/11/24 07:48:30.768387
// -----------------------------------------------------------------------------

//! The packaging scripts call each installer what `installer_name` calls it. The scripts can't ask
//! the program (they also run where no Rust is installed), so their text is checked instead.

use orin_update::target::{current_version, installer_name};
use std::{fs, path::Path};

/// The text of `script` in the packaging folder.
fn packaging(script: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../packaging")
        .join(script);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The name for `target` with `placeholder` where a script has the version.
fn name_with(placeholder: &str, target: &str) -> String {
    let version = current_version();
    installer_name(&version, target).replace(&version.to_string(), placeholder)
}

#[test]
fn contract_the_packaging_scripts_use_the_installers_names() {
    let windows = "windows-x86_64";
    let setup = name_with("{#AppVersion}", windows);
    let setup = setup.strip_suffix(".exe").expect("a Windows installer");
    for (script, expected) in [
        ("windows/orin.iss", format!("OutputBaseFilename={setup}")),
        (
            "windows/build-installer.ps1",
            format!("\"{}\"", name_with("$version", windows)),
        ),
        (
            "linux/build-installer.sh",
            format!("$output/{}\"", name_with("$version", "linux-x86_64")),
        ),
        (
            "macos/build-installer.sh",
            format!("$output/{}\"", name_with("$version", "macos-aarch64")),
        ),
    ] {
        assert!(
            packaging(script).contains(&expected),
            "{script} doesn't name its installer {expected}"
        );
    }
}

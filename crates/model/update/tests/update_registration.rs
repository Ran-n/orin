// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/15 00:23:07.010372
//+ Revised: 	2026/11/18 13:04:11.492191
// -----------------------------------------------------------------------------

//! The version Windows shows for an installed Orin, against the real registry: every test uses
//! a key of its own, `HKEY_CURRENT_USER\Software\Orin test …`, never the real
//! registration, and deletes it afterwards.
#![cfg(windows)]

use orin_update::registration::{APP_ID, APP_PATH, Registration, sync, uninstall_key};
use std::{path::Path, process::Command};

use orin_update::testing::registry::Installed;

const FOLDER: &str = "C:\\Users\\me\\AppData\\Local\\Programs\\Orin";

fn installed(name: &str) -> Installed {
    Installed::new(name, Path::new(FOLDER))
}

fn synced(installed: &Installed, executable: &Path, version: &str) -> Registration {
    sync(&installed.key, executable, &version.parse().unwrap()).unwrap()
}

#[test]
fn integration_an_updated_installation_shows_its_new_version() {
    let installed = installed("updated");
    assert_eq!(
        synced(&installed, &installed.executable(), "1.4.2"),
        Registration::Updated
    );
    assert_eq!(installed.value("DisplayVersion"), "1.4.2");
    assert_eq!(installed.value("DisplayName"), "Orin");
    for name in ["MajorVersion", "VersionMajor"] {
        assert_eq!(installed.value(name), "0x1", "{name}");
    }
    for name in ["MinorVersion", "VersionMinor"] {
        assert_eq!(installed.value(name), "0x4", "{name}");
    }
    assert_eq!(
        installed.value(APP_PATH),
        installed.folder.to_string_lossy(),
        "the folder is left as the installer wrote it"
    );
}

#[test]
fn integration_a_registration_that_is_already_right_is_left_alone() {
    let installed = installed("current");
    assert_eq!(
        synced(&installed, &installed.executable(), "1.4.2"),
        Registration::Updated
    );
    assert_eq!(
        synced(&installed, &installed.executable(), "1.4.2"),
        Registration::Current
    );
    assert_eq!(installed.value("DisplayVersion"), "1.4.2");
}

#[test]
fn integration_an_old_installers_name_is_corrected_even_at_the_same_version() {
    let installed = installed("name");
    assert_eq!(
        synced(&installed, &installed.executable(), "0.3.0"),
        Registration::Updated
    );
    assert_eq!(installed.value("DisplayName"), "Orin");
    assert_eq!(installed.value("DisplayVersion"), "0.3.0");
}

#[test]
fn integration_a_portable_copy_elsewhere_leaves_the_installation_alone() {
    let installed = installed("portable");
    let portable = Path::new("D:\\Downloads\\orin-1.4.2-windows-x86_64.exe");
    assert_eq!(
        synced(&installed, portable, "1.4.2"),
        Registration::NotInstalled
    );
    assert_eq!(installed.value("DisplayVersion"), "0.3.0");
    assert_eq!(installed.value("DisplayName"), "Orin version 0.3.0");
}

#[test]
fn integration_nothing_registered_is_not_an_installation() {
    let key = format!("Software\\Orin test missing-{}", std::process::id());
    let executable = Path::new("C:\\Programs\\Orin\\orin.exe");
    assert_eq!(
        sync(&key, executable, &"1.4.2".parse().unwrap()).unwrap(),
        Registration::NotInstalled
    );
    let created = Command::new("reg")
        .args(["query", &format!("HKCU\\{key}")])
        .output()
        .unwrap();
    assert!(!created.status.success(), "the check created the key");
}

#[test]
fn integration_a_registration_without_a_folder_is_not_this_installation() {
    let installed = installed("folderless");
    let output = installed.reg(&["delete", "/v", APP_PATH, "/f"]);
    assert!(output.status.success());
    assert_eq!(
        synced(&installed, &installed.executable(), "1.4.2"),
        Registration::NotInstalled
    );
    assert_eq!(installed.value("DisplayVersion"), "0.3.0");
}

#[test]
fn integration_a_name_without_a_version_is_kept_as_the_installer_wrote_it() {
    let installed = installed("named");
    installed.set("DisplayName", "REG_SZ", "Orin Installer Test");
    assert_eq!(
        synced(&installed, &installed.executable(), "1.4.2"),
        Registration::Updated
    );
    assert_eq!(installed.value("DisplayName"), "Orin Installer Test");
    assert_eq!(installed.value("DisplayVersion"), "1.4.2");
}

/// The key the app keeps in step is the one the installer script registers, and the installer
/// registers a name without a version.
#[test]
fn contract_the_key_is_the_installers_app_id() {
    let script = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packaging/windows/orin.iss"),
    )
    .unwrap();
    let id = script
        .lines()
        .find_map(|line| line.trim().strip_prefix("#define AppId \"{{"))
        .expect("a default AppId")
        .trim_end_matches(['"', '}']);
    assert_eq!(APP_ID, id);
    assert_eq!(
        uninstall_key(APP_ID),
        "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{A79D4647-CB82-4B48-90B2-18D32F8A43C5}_is1"
    );
    assert!(
        script
            .lines()
            .any(|line| line == "UninstallDisplayName={#AppName}"),
        "the installer registers a name without a version"
    );
}

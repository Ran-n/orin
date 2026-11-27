// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/15 19:26:22.036211
//+ Revised: 	2026/11/25 19:51:00.426513
// -----------------------------------------------------------------------------

//! Tests of which installation a registration is, and what it should show. The real registry is
//! exercised by `tests/update_registration.rs`.

use super::*;
use proptest::prelude::*;

#[cfg(windows)]
#[test]
fn unit_the_installed_folder_matches_whatever_its_case_or_trailing_separator() {
    let executable = Path::new("C:\\Users\\me\\AppData\\Local\\Programs\\Orin\\orin.exe");
    for registered in [
        "C:\\Users\\me\\AppData\\Local\\Programs\\Orin",
        "C:\\Users\\me\\AppData\\Local\\Programs\\Orin\\",
        "c:\\users\\ME\\appdata\\local\\programs\\orin",
        "C:/Users/me/AppData/Local/Programs/Orin/",
    ] {
        assert!(same_folder(registered, executable), "{registered}");
    }
}

#[cfg(windows)]
#[test]
fn unit_another_folder_is_not_the_installed_one() {
    let executable = Path::new("D:\\Downloads\\orin-0.3.0-windows-x86_64.exe");
    for registered in [
        "C:\\Users\\me\\AppData\\Local\\Programs\\Orin",
        "D:\\Downloads\\Orin",
        "D:\\Download",
        "",
    ] {
        assert!(!same_folder(registered, executable), "{registered}");
    }
    assert!(!same_folder("", Path::new("")), "a path without a folder");
}

#[test]
fn unit_the_shown_name_drops_an_old_installers_version() {
    assert_eq!(display_name("Orin version 0.3.0"), "Orin");
    assert_eq!(
        display_name("Orin Installer Test version 1.2.3-rc.1"),
        "Orin Installer Test"
    );
    assert_eq!(display_name("Orin"), "Orin");
    assert_eq!(display_name("Orin Installer Test"), "Orin Installer Test");
    assert_eq!(display_name(""), "");
}

#[test]
fn unit_the_key_is_the_one_inno_setup_registers() {
    assert_eq!(
        uninstall_key("ABC-123"),
        "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{ABC-123}_is1"
    );
    assert!(key().ends_with("_is1") || std::env::var_os("ORIN_UPDATE_REGISTRATION").is_some());
}

proptest! {
    #[test]
    fn property_a_name_is_never_left_with_a_version(
        name in "[A-Za-z]{1,8}( [A-Za-z]{1,8}){0,2}",
        version in "[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}",
    ) {
        prop_assume!(!name.contains(" version"));
        let registered = format!("{name} version {version}");
        prop_assert_eq!(display_name(&registered), name.as_str());
        prop_assert_eq!(display_name(&name), name.as_str());
    }

    #[cfg(windows)]
    #[test]
    fn property_a_folder_always_matches_an_executable_inside_it(
        parts in proptest::collection::vec("[A-Za-z0-9 ]{1,8}", 1..5),
        upper in any::<bool>(),
        trailing in any::<bool>(),
    ) {
        let folder = format!("C:\\{}", parts.join("\\"));
        let executable = format!("{folder}\\orin.exe");
        let mut registered = if upper { folder.to_uppercase() } else { folder.clone() };
        if trailing {
            registered.push('\\');
        }
        prop_assert!(same_folder(&registered, Path::new(&executable)));
        let other = format!("{}x", folder);
        prop_assert!(!same_folder(&other, Path::new(&executable)));
    }
}

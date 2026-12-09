// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:51.544125
//+ Revised: 	2026/11/30 05:41:51.544125
// -----------------------------------------------------------------------------

//! Folders come from the files' parents, and the list is cut past its limit.

use super::*;

#[test]
fn unit_folders_are_derived_from_the_files() {
    let files = ["src/ui/view.rs", "src/app.rs", "README.md", "src/app.rs"];
    let listed = with_folders(files.iter().map(|file| (*file).to_owned()).collect());
    assert_eq!(
        listed.paths,
        [
            "README.md",
            "src/app.rs",
            "src/ui/view.rs",
            "src/",
            "src/ui/"
        ]
    );
    assert!(!listed.cut);
}

#[test]
fn unit_past_the_limit_the_list_is_cut() {
    let files: Vec<String> = (0..=MAX_MENTIONABLE)
        .map(|index| format!("{index}.rs"))
        .collect();
    let listed = with_folders(files);
    assert!(listed.cut);
    assert_eq!(listed.paths.len(), MAX_MENTIONABLE);
}

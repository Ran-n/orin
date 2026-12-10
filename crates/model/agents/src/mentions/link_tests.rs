/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:43.348451
+ Revised: 	2026/12/10 00:31:43.348451
*/

//! Mentions turned into links: a project that can't be read sends no links, a path outside the
//! project is no link, and a share's path keeps its host in the `file://` URL.

use super::*;
use std::{fs, path::Path};

#[test]
fn unit_a_project_folder_that_is_missing_gives_no_links() {
    let temp = tempfile::tempdir().unwrap();
    let missing = temp.path().join("no-such-project");
    assert!(links(&missing, "@a.rs").is_empty());
    assert_eq!(link_to(&missing, "a.rs"), None);
}

#[test]
fn unit_a_mention_outside_the_project_or_naming_only_its_root_is_no_link() {
    let temp = tempfile::tempdir().unwrap();
    let project = temp.path().join("project");
    fs::create_dir(&project).unwrap();
    fs::write(temp.path().join("outside.txt"), "x").unwrap();
    fs::write(project.join("inside.txt"), "y").unwrap();
    assert!(link_to(&project, "../outside.txt").is_none());
    assert!(link_to(&project, "/").is_none());
    assert!(link_to(&project, "inside.txt").is_some());
}

#[test]
fn unit_a_share_path_keeps_its_host_in_the_file_url() {
    assert_eq!(
        file_uri(Path::new("//server/share/a b.rs")),
        "file://server/share/a%20b.rs"
    );
}

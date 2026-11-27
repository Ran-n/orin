// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:09:32.269174
//+ Revised: 	2026/11/26 15:30:44.089852
// -----------------------------------------------------------------------------

//! Where the links agents write lead.

use super::{ReplyLink, reply_link};
use std::path::{Path, PathBuf};

fn file(path: &str) -> ReplyLink {
    ReplyLink::File(PathBuf::from(path))
}

/// A project folder in the system's own form, with a space in its name.
fn root() -> &'static Path {
    Path::new(if cfg!(windows) {
        "C:/work/my demo"
    } else {
        "/work/my demo"
    })
}

#[test]
fn unit_relative_links_open_in_the_project_and_addresses_in_the_browser() {
    assert_eq!(reply_link(root(), "src/main.rs"), file("src/main.rs"));
    assert_eq!(reply_link(root(), "/README.md"), file("README.md"));
    assert_eq!(reply_link(root(), "my%20notes.md#top"), file("my notes.md"));
    for address in [
        "https://example.com",
        "http://localhost:8080",
        "mailto:a@b.c",
    ] {
        assert_eq!(
            reply_link(root(), address),
            ReplyLink::External(address.into())
        );
    }
    assert_eq!(reply_link(root(), "#summary"), ReplyLink::Here);
    assert_eq!(reply_link(root(), ""), ReplyLink::Here);
}

#[test]
fn regression_a_line_after_the_path_is_not_part_of_its_name() {
    for link in [
        "src/main.rs:42",
        "src/main.rs:42:7",
        "src/main.rs:42-50",
        "src/main.rs#L42",
    ] {
        assert_eq!(reply_link(root(), link), file("src/main.rs"), "{link}");
    }
}

#[test]
fn regression_a_full_path_inside_the_project_opens_its_file() {
    // A full path used to do nothing on Windows, and to miss the file elsewhere.
    let full = format!("{}/src/main.rs", root().display());
    let encoded = full.replace(' ', "%20");
    let slash = if cfg!(windows) { "/" } else { "" };
    for link in [
        full.clone(),
        encoded.clone(),
        format!("{full}:42"),
        format!("file://{slash}{encoded}#L3"),
    ] {
        assert_eq!(reply_link(root(), &link), file("src/main.rs"), "{link}");
    }
}

#[test]
fn unit_what_is_not_in_the_project_is_outside_it() {
    for link in ["../secrets.txt", "src/../../secrets.txt"] {
        assert_eq!(reply_link(root(), link), ReplyLink::Outside, "{link}");
    }
}

#[test]
fn regression_an_address_orin_doesnt_open_isnt_said_to_be_outside_the_project() {
    // They were all said to lead outside the project, which they don't.
    for link in [
        "ftp://example.com/a",
        "javascript:alert(1)",
        "%zz",
        "tel:+15550100",
    ] {
        assert_eq!(reply_link(root(), link), ReplyLink::Unopenable, "{link}");
    }
}

#[cfg(windows)]
#[test]
fn platform_drives_compare_without_case_and_other_drives_are_outside() {
    let verbatim = Path::new(r"\\?\C:\work\demo");
    assert_eq!(
        reply_link(verbatim, r"c:\Work\demo\src\a.rs:3"),
        file(r"src\a.rs")
    );
    assert_eq!(
        reply_link(verbatim, "D:/work/demo/a.rs"),
        ReplyLink::Outside
    );
    assert_eq!(
        reply_link(verbatim, "C:/work/demo-old/a.rs"),
        ReplyLink::Outside,
        "a sibling whose name starts the same"
    );
    assert_eq!(reply_link(verbatim, "C:/work/demo"), ReplyLink::Outside);
    assert_eq!(
        reply_link(verbatim, "C:/work/demo/../x.rs"),
        ReplyLink::Outside
    );
}

#[test]
fn regression_a_file_address_never_opens_as_a_web_or_share_address() {
    // `file://mailto:…` was classed as a mail link and handed to the system whole, prefix included.
    for link in [
        "file://mailto:x@example.com/share",
        "file://https://example.com",
        "file://server/share/a.rs",
    ] {
        assert_eq!(reply_link(root(), link), ReplyLink::Outside, "{link}");
    }
}

#[test]
fn regression_a_full_path_beside_the_project_is_outside_it() {
    // On Linux and macOS it opened as a project file of the same name, or failed to read.
    let elsewhere = if cfg!(windows) {
        "file:///C:/etc/hosts"
    } else {
        "file:///etc/hosts"
    };
    for link in ["/work/other/a.rs", elsewhere] {
        assert_eq!(reply_link(root(), link), ReplyLink::Outside, "{link}");
    }
    assert_eq!(
        reply_link(root(), "/src/main.rs"),
        file("src/main.rs"),
        "from the project's root"
    );
}

#[cfg(windows)]
#[test]
fn regression_a_full_path_without_its_drive_opens_the_project_file() {
    // Agents on Windows also write `/work/demo/x`: it was said to lead outside the project.
    assert_eq!(
        reply_link(root(), "/work/my demo/src/main.rs:4"),
        file("src/main.rs")
    );
}

#[test]
fn regression_a_link_from_the_root_opens_a_project_file_whose_folder_names_the_drives_first() {
    // With the project under a top folder of the same name (`/src/...` in `C:\src\proj`), the
    // project's own file was said to lead outside it.
    let project = tempfile::tempdir().unwrap();
    let first = project
        .path()
        .components()
        .find_map(|part| match part {
            std::path::Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .unwrap();
    std::fs::create_dir(project.path().join(&first)).unwrap();
    std::fs::write(project.path().join(&first).join("main.rs"), "").unwrap();
    let link = format!("/{first}/main.rs");
    assert_eq!(
        reply_link(project.path(), &link),
        ReplyLink::File(Path::new(&first).join("main.rs"))
    );
    let elsewhere = format!("/{first}/not-in-the-project.rs");
    assert_eq!(reply_link(project.path(), &elsewhere), ReplyLink::Outside);
}

#[cfg(windows)]
#[test]
fn regression_a_drive_path_with_a_broken_escape_is_unopenable_not_outside() {
    // It was said to lead outside the project, though the same name written relatively wasn't.
    assert_eq!(
        reply_link(root(), "C:/work/my demo/100%-done.md"),
        ReplyLink::Unopenable
    );
}

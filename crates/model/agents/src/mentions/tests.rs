// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:50.103860
//+ Revised: 	2026/11/30 05:41:50.103860
// -----------------------------------------------------------------------------

//! Mentions found in a message's text, and the links they become.

use super::*;
use std::fs;

#[test]
fn unit_bare_and_quoted_mentions_are_found() {
    let text = "@src/app.rs and @\"docs/my notes.md\" then\n@src/ui/";
    assert_eq!(
        mentioned(text),
        ["src/app.rs", "docs/my notes.md", "src/ui/"]
    );
}

#[test]
fn unit_an_at_inside_a_word_is_no_mention() {
    assert!(mentioned("write to me@host.org").is_empty());
    assert!(mentioned("@ alone, and @\"unclosed").is_empty());
}

#[test]
fn unit_a_duplicate_gives_one_path() {
    assert_eq!(mentioned("@a.rs then @a.rs again"), ["a.rs"]);
}

#[test]
fn unit_file_urls_encode_what_a_url_cannot_hold() {
    if cfg!(windows) {
        let local = file_uri(Path::new(r"\\?\C:\Users\me\my notes#1.md"));
        assert_eq!(local, "file:///C:/Users/me/my%20notes%231.md");
        assert_eq!(
            file_uri(Path::new(r"\\?\UNC\server\share\a.rs")),
            "file://server/share/a.rs"
        );
    } else {
        assert_eq!(
            file_uri(Path::new("/home/me/my notes.md")),
            "file:///home/me/my%20notes.md"
        );
    }
    assert!(file_uri(&std::env::temp_dir().join("ñ.rs")).ends_with("%C3%B1.rs"));
}

#[test]
fn unit_only_what_exists_inside_the_project_becomes_a_link() {
    let outside = tempfile::tempdir().unwrap();
    let root = outside.path().join("project");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/app.rs"), "").unwrap();
    fs::write(outside.path().join("secret.txt"), "").unwrap();
    let text = "@src/app.rs @src/ @src @missing.rs @../secret.txt @src/app.rs";
    let links = links(&root, text);
    let names: Vec<&str> = links.iter().map(|link| link.name.as_str()).collect();
    assert_eq!(
        names,
        ["src/app.rs", "src/"],
        "`src` is the same folder as `src/`"
    );
    assert!(links[0].uri.starts_with("file://") && links[0].uri.ends_with("/project/src/app.rs"));
}

#[test]
fn unit_a_line_suffix_gives_a_link_to_those_lines() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("a.rs"), "").unwrap();
    let links = links(folder.path(), "@a.rs#5-10 and @a.rs#7");
    let uris: Vec<&str> = links.iter().map(|link| link.uri.as_str()).collect();
    assert_eq!(uris.len(), 2, "{uris:?}");
    assert!(uris[0].ends_with("/a.rs#L5-10"), "{uris:?}");
    assert!(uris[1].ends_with("/a.rs#L7"), "{uris:?}");
    assert_eq!(
        links[0].name, "a.rs",
        "the name is the path without its lines"
    );
}

#[test]
fn unit_a_backward_range_is_no_range() {
    assert_eq!(split_lines("a.rs#10-5"), ("a.rs#10-5", None));
    assert_eq!(split_lines("a.rs#0"), ("a.rs#0", None));
    assert_eq!(split_lines("a.rs#x-2"), ("a.rs#x-2", None));
    assert_eq!(split_lines("#5"), ("#5", None));
    assert_eq!(split_lines("a.rs#5-10"), ("a.rs", Lines::new(5, 10)));
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("a.rs"), "").unwrap();
    assert!(links(folder.path(), "@a.rs#10-5").is_empty());
}

#[test]
fn unit_lines_are_named_as_the_message_box_and_mentions_name_them() {
    let range = Lines::new(5, 10).unwrap();
    let one = Lines::new(5, 5).unwrap();
    assert_eq!(
        (range.label(), one.label()),
        ("lines 5–10".into(), "line 5".into())
    );
    assert_eq!(
        (range.suffix(), one.suffix()),
        ("#5-10".into(), "#5".into())
    );
    assert_eq!(
        (range.fragment(), one.fragment()),
        ("#L5-10".into(), "#L5".into())
    );
}

#[test]
fn unit_quoted_lines_sit_in_a_fence_their_text_cannot_close() {
    let selection = SelectedLines {
        name: "src/app.rs".into(),
        lines: Lines::new(5, 6).unwrap(),
        text: "let a = \"```\";\nlet b = 2;".into(),
    };
    assert_eq!(selection.mention(), "src/app.rs#5-6");
    assert_eq!(
        selection.quoted(),
        "Selected lines 5–6 of src/app.rs:\n\n````\nlet a = \"```\";\nlet b = 2;\n````"
    );
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 11:12:56.867517
//+ Revised: 	2026/11/26 15:30:44.917546
// -----------------------------------------------------------------------------

//! Links followed from the Markdown preview.

use super::*;
use crate::markdown_view::{LINK_OUTSIDE_PROJECT, LINK_UNOPENABLE};
use orin_markdown::link_target;

/// Follow `destination`, a link in `docs/guide.md`, and return the banner's message.
fn follow(
    code: &Entity<CodeView>,
    shared: &Entity<Shared>,
    destination: &str,
    cx: &mut TestAppContext,
) -> Option<String> {
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    let target = link_target(Path::new("docs/guide.md"), destination);
    window.update(|window, cx| code.update(cx, |code, cx| code.follow_link(target, window, cx)));
    shared.read_with(window, |shared, _| shared.error.clone())
}

#[gpui::test]
fn regression_a_link_orin_cant_open_says_why(cx: &mut TestAppContext) {
    // It did nothing at all, while the same link in an agent's reply said why.
    let (code, _, shared) = code_view(cx);
    let said = follow(&code, &shared, "../../secret.txt", cx);
    assert_eq!(said.as_deref(), Some(LINK_OUTSIDE_PROJECT));
    let said = follow(&code, &shared, "100%-done.md", cx);
    assert_eq!(said.as_deref(), Some(LINK_UNOPENABLE));
    let said = follow(&code, &shared, "ftp://host/file", cx);
    assert_eq!(said.as_deref(), Some(LINK_UNOPENABLE));
}

#[gpui::test]
fn component_a_link_to_a_project_file_opens_it_and_an_anchor_does_nothing(cx: &mut TestAppContext) {
    let (code, _, shared) = code_view(cx);
    assert_eq!(follow(&code, &shared, "#heading", cx), None);
    follow(&code, &shared, "../README.md", cx);
    shared.read_with(cx, |shared, _| {
        assert_eq!(
            shared.settings.selected_file,
            Some(PathBuf::from("README.md"))
        );
    });
}

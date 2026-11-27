// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:19.827607
//+ Revised: 	2026/11/27 00:32:27.225115
// -----------------------------------------------------------------------------

//! The shared state as it starts.

use super::Shared;
use orin_settings::{Page, WorkspaceSettings};

#[test]
fn unit_a_new_shared_state_is_clean_and_open() {
    let shared = Shared::new(WorkspaceSettings::default(), Some("broken".into()));
    assert!(shared.dirty.is_none());
    assert!(!shared.closing);
    assert_eq!(shared.error.as_deref(), Some("broken"));
}

#[test]
fn unit_home_is_the_regions_only_while_a_folder_is_open() {
    let mut shared = Shared::new(WorkspaceSettings::default(), None);
    assert_eq!(shared.home(), Some(Page::Welcome));
    shared.folder_open = true;
    assert_eq!(shared.home(), None);
}

#[test]
fn unit_a_message_a_newer_one_replaced_is_kept_for_its_owner_once() {
    let mut shared = Shared::new(WorkspaceSettings::default(), Some("conflict".into()));
    shared.show("quit held".into());
    assert!(shared.take_displaced("conflict"));
    assert!(!shared.take_displaced("conflict"));
}

#[test]
fn unit_a_dismissed_or_repeated_message_is_not_kept() {
    let mut shared = Shared::new(WorkspaceSettings::default(), Some("conflict".into()));
    shared.show("conflict".into());
    shared.error = None;
    shared.show("other".into());
    assert!(!shared.take_displaced("conflict"));
}

#[test]
fn unit_a_message_shown_again_is_no_longer_displaced() {
    let mut shared = Shared::new(WorkspaceSettings::default(), Some("conflict".into()));
    shared.show("other".into());
    shared.show("conflict".into());
    assert!(!shared.take_displaced("conflict"));
    assert!(shared.take_displaced("other"));
}

#[test]
fn unit_only_the_latest_displaced_messages_are_kept() {
    let mut shared = Shared::new(WorkspaceSettings::default(), Some("first".into()));
    for message in 0..=super::store::MAX_DISPLACED {
        shared.show(message.to_string());
    }
    assert!(!shared.take_displaced("first"));
    assert!(shared.take_displaced("0"));
}

/// A part of the window, as every component holds the shared state.
struct Part(gpui::Entity<Shared>);

impl crate::shared::SharedAccess for Part {
    fn shared(&self) -> &gpui::Entity<Shared> {
        &self.0
    }
}

/// The shared state of a window that has begun to close.
fn closing(cx: &mut gpui::TestAppContext) -> gpui::Entity<Shared> {
    use gpui::AppContext;
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    shared.update(cx, |shared, _| shared.closing = true);
    shared
}

#[gpui::test]
fn regression_no_part_changes_the_settings_once_orin_closes(cx: &mut gpui::TestAppContext) {
    // The final save had its copy already: a shortcut's change showed, and was lost.
    use crate::shared::SharedAccess;
    let shared = closing(cx);
    let part = Part(shared.clone());
    cx.update(|cx| {
        part.step_text_size(1., cx);
        part.edit_settings(cx, |settings| settings.markdown_preview = true);
    });
    shared.read_with(cx, |shared, _| {
        assert_eq!(shared.settings, WorkspaceSettings::default());
        assert!(shared.dirty.is_none(), "nothing to save");
    });
}

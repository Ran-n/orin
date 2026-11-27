// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 13:19:40.710785
//+ Revised: 	2026/11/26 15:30:44.366627
// -----------------------------------------------------------------------------

//! A session with a message typed but not sent isn't closed under it.

use super::session_tests::{Background, list_of, shared};
use crate::editor::TextValue;
use gpui::TestAppContext;
use orin_editor::EditorBuffer;

#[gpui::test]
fn regression_closing_a_session_with_an_unsent_message_is_refused(cx: &mut TestAppContext) {
    // × stopped the session and dropped the draft with it, without a word.
    let shared = shared(Background::Working, cx);
    let list = list_of(1, &shared, cx);
    list.update(cx, |list, cx| {
        let composer = list.agents[0].view.read(cx).composer.clone();
        composer.update(cx, |editor, _| {
            editor.value = TextValue::Prompt(EditorBuffer::new("half a thought".into()));
        });
        list.close(0, cx);
        assert_eq!(list.agents.len(), 1, "still listed");
    });
    shared.read_with(cx, |shared, _| {
        let said = shared.error.as_deref().unwrap_or_default();
        assert!(said.contains("unsent"), "{said}");
    });
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:31.264359
+ Revised: 	2026/12/27 04:09:31.264359
*/

//! What the window goes on offering when its language changes under it.

use super::{draw, has, open};
use crate::workspace::{Held, holding::FolderChange};
use gpui::TestAppContext;
use orin_i18n::{Language, within};
use orin_settings::WorkspaceSettings;

#[gpui::test]
fn regression_a_question_said_in_another_language_keeps_its_way_on(cx: &mut TestAppContext) {
    // The banner was compared with the words of the language in use, so changing it took the
    // buttons away and left the question.
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    for (held, button) in [
        (Held::Quit, "discard-close"),
        (Held::QuitAfterSave, "discard-close"),
        (
            Held::FolderChange(FolderChange::Close),
            "stop-agents-continue",
        ),
    ] {
        view.update(cx, |workspace, cx| workspace.hold(held.clone(), cx));
        within(Language::Galician, || {
            assert!(has(&draw(&view, 1440., cx), button), "{held:?}");
            view.read_with(cx, |workspace, cx| {
                assert_eq!(workspace.held_in_banner(cx), Some(&held));
            });
        });
    }
}

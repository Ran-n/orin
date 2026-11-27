// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:57:09.774991
//+ Revised: 	2026/11/24 07:49:15.918572
// -----------------------------------------------------------------------------

//! The find bar's matches follow the text: an edit, an undo or a reload while the bar is open
//! never leaves offsets that belong to the text as it was.

use super::*;

/// A file holding `text` with the find bar open on `query`.
fn finding<'a>(
    cx: &'a mut TestAppContext,
    text: &str,
    query: &str,
) -> (
    TempDir,
    Project,
    Entity<TextEditor>,
    &'a mut VisualTestContext,
) {
    let (directory, project, editor, cx) = file_editor(cx, text);
    update(&editor, cx, |view, _, cx| view.select(0..0, cx));
    cx.simulate_keystrokes("ctrl-h");
    cx.simulate_input(query);
    (directory, project, editor, cx)
}

fn set_replacement(editor: &Entity<TextEditor>, cx: &mut VisualTestContext, text: &str) {
    update(editor, cx, |view, _, cx| {
        let field = view.find.as_ref().unwrap().replacement.clone();
        field.update(cx, |field, cx| field.replace(0..0, text, cx));
    });
}

fn text_of(editor: &Entity<TextEditor>, cx: &mut VisualTestContext) -> String {
    update(editor, cx, |view, _, _| view.buffer().text().to_owned())
}

#[gpui::test]
fn regression_replace_all_after_an_edit_replaces_what_is_there_now(cx: &mut TestAppContext) {
    // The matches of the old text were used: it panicked past the end, or replaced other text.
    let (_directory, _project, editor, cx) = finding(cx, "é one é one é one", "one");
    set_replacement(&editor, cx, "two");
    update(&editor, cx, |view, _, cx| {
        view.replace(0..view.buffer().text().len(), "é one", cx);
        view.replace_every(cx);
    });
    assert_eq!(text_of(&editor, cx), "é two");
}

#[gpui::test]
fn regression_replace_one_and_stepping_after_an_undo_use_the_restored_text(
    cx: &mut TestAppContext,
) {
    let (_directory, _project, editor, cx) = finding(cx, "one", "one");
    set_replacement(&editor, cx, "two");
    update(&editor, cx, |view, _, cx| {
        view.replace(0..0, "before ", cx);
        view.refresh_matches(cx);
        view.undo(cx);
        view.replace_current(cx);
    });
    assert_eq!(text_of(&editor, cx), "two");
    update(&editor, cx, |view, _, cx| {
        view.undo(cx);
        view.step_match(crate::editor::Step::Next, cx);
        assert_eq!(view.buffer().selection(), 0..3);
        view.replace(0..3, "other", cx);
        view.step_match(crate::editor::Step::Next, cx);
        assert!(view.find.as_ref().unwrap().matches.is_empty());
    });
}

#[gpui::test]
fn regression_the_bar_counts_the_matches_of_the_text_on_screen(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = finding(cx, "one one", "one");
    update(&editor, cx, |view, _, cx| view.replace(0..4, "", cx));
    cx.run_until_parked();
    update(&editor, cx, |view, _, _| {
        let state = view.find.as_ref().unwrap();
        assert_eq!(state.matches.iter().collect::<Vec<_>>(), [&(0..3)]);
        assert_eq!(state.found_in, view.buffer().revision());
    });
}

#[gpui::test]
fn component_moving_the_caret_keeps_the_matches(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = finding(cx, "one one", "one");
    update(&editor, cx, |view, _, cx| {
        view.step_match(crate::editor::Step::Next, cx);
        view.select(0..0, cx);
    });
    cx.run_until_parked();
    update(&editor, cx, |view, _, _| {
        assert_eq!(
            view.find.as_ref().unwrap().current,
            Some(1),
            "the text is the same"
        );
    });
}

#[gpui::test]
fn regression_tab_in_the_find_bar_goes_to_the_next_control(cx: &mut TestAppContext) {
    // It typed four spaces into the query.
    let (_directory, _project, editor, cx) = finding(cx, "one", "one");
    cx.simulate_keystrokes("tab");
    update(&editor, cx, |view, window, cx| {
        let query = view.find.as_ref().unwrap().query.read(cx);
        assert_eq!(query.buffer().text(), "one");
        assert!(!query.focus.is_focused(window));
    });
    cx.simulate_keystrokes("shift-tab");
    update(&editor, cx, |view, window, cx| {
        let query = view.find.as_ref().unwrap().query.read(cx);
        assert!(query.focus.is_focused(window));
    });
}

#[gpui::test]
fn regression_the_find_bar_leaves_the_first_lines_in_view(cx: &mut TestAppContext) {
    // It floated over them, so a match on the first lines was out of sight.
    let (_directory, _project, editor, cx) = finding(cx, "one", "one");
    cx.run_until_parked();
    update(&editor, cx, |view, _, _| {
        let controls = view.controls.borrow();
        let bar = &controls["find-bar"];
        let text = &controls[&view.id];
        assert!(bar.height > 0.);
        assert!(
            bar.y + bar.height <= text.y,
            "the bar ends at {}, the text starts at {}",
            bar.y + bar.height,
            text.y
        );
    });
}

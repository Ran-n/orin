// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:27:18.127917
//+ Revised: 	2026/11/25 19:51:07.778049
// -----------------------------------------------------------------------------

//! A reload from disk keeps the reader's place: the caret, the selection, the view and undo.

use super::*;

/// Far more lines than the window shows.
const ROWS: usize = 400;

/// `rows` numbered lines.
fn numbered(rows: usize) -> String {
    (0..rows).map(|row| format!("row {row}\n")).collect()
}

/// Write `text` over the file and reload the editor from it.
fn reload(
    (directory, project): (&TempDir, &Project),
    text: &str,
    editor: &Entity<TextEditor>,
    cx: &mut VisualTestContext,
) {
    fs::write(directory.path().join("file.rs"), text).unwrap();
    let disk = project.read_file(Path::new("file.rs")).unwrap();
    update(editor, cx, |view, _, cx| view.reload_from_disk(disk, cx));
    cx.run_until_parked();
}

#[gpui::test]
fn regression_a_reload_keeps_the_caret_and_the_view_where_they_were(cx: &mut TestAppContext) {
    // The caret went to the end of the file, and the view followed it there.
    let text = numbered(ROWS);
    let (directory, project, editor, cx) = file_editor(cx, &text);
    let caret = text.find("row 10\n").unwrap();
    update(&editor, cx, |view, _, cx| view.select(caret..caret, cx));
    cx.run_until_parked();
    reload((&directory, &project), &text, &editor, cx);
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.caret(), caret);
        assert_eq!(view.first_visible_line(), Some(0));
    });
}

#[gpui::test]
fn regression_a_reload_moves_the_selection_with_the_text_around_it(cx: &mut TestAppContext) {
    // Everything was replaced, so nothing of what was selected stayed selected.
    let text = numbered(ROWS);
    let (directory, project, editor, cx) = file_editor(cx, &text);
    let start = text.find("row 30\n").unwrap();
    update(&editor, cx, |view, _, cx| {
        view.select(start..start + 6, cx);
        view.shown_caret = Some(view.caret());
    });
    cx.run_until_parked();
    let changed = text.replacen("row 4\n", "row four\nand more\n", 1);
    reload((&directory, &project), &changed, &editor, cx);
    update(&editor, cx, |view, _, _| {
        let selection = view.buffer().selection();
        assert_eq!(&view.buffer().text()[selection], "row 30");
        assert_eq!(view.first_visible_line(), Some(0), "the view stayed");
    });
}

#[gpui::test]
fn component_a_selection_inside_the_replaced_text_stays_within_it(cx: &mut TestAppContext) {
    let (directory, project, editor, cx) = file_editor(cx, "start é long middle end");
    update(&editor, cx, |view, _, cx| view.select(9..16, cx));
    reload((&directory, &project), "start é ñ end", &editor, cx);
    update(&editor, cx, |view, _, _| {
        let selection = view.buffer().selection();
        assert_eq!(view.buffer().text(), "start é ñ end");
        assert!(selection.end <= "start é ñ".len(), "{selection:?}");
        assert_eq!(view.caret(), selection.end);
    });
}

#[gpui::test]
fn component_a_shift_move_after_a_reload_extends_from_the_same_end(cx: &mut TestAppContext) {
    let (directory, project, editor, cx) = file_editor(cx, "one two");
    cx.simulate_keystrokes("ctrl-end shift-left shift-left shift-left");
    reload((&directory, &project), "zero one two", &editor, cx);
    cx.simulate_keystrokes("shift-left");
    update(&editor, cx, |view, _, _| {
        let selection = view.buffer().selection();
        assert_eq!(&view.buffer().text()[selection], " two");
    });
}

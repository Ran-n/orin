// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:41.737619
//+ Revised: 	2026/11/24 07:49:15.796466
// -----------------------------------------------------------------------------

//! Editing a file: saving, long files, and lines that are never wrapped.

use super::*;
use crate::editor::Vertical;

#[gpui::test]
fn file_save_event_and_acknowledgement_keep_inflight_edits_dirty(cx: &mut TestAppContext) {
    let (_directory, project, editor, cx) = file_editor(cx, "before\r\n");
    let events = Rc::new(RefCell::new(Vec::new()));
    let output = events.clone();
    let _subscription = editor.update(cx, |_, cx| {
        cx.subscribe(&editor, move |_, _, action, _| {
            output.borrow_mut().push(action.clone())
        })
    });
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("saved");
    cx.simulate_keystrokes("ctrl-s");
    assert!(matches!(events.borrow().as_slice(), [EditorAction::Save]));
    let saved = update(&editor, cx, |view, _, _| {
        project
            .save_file(view.document().unwrap().original(), view.buffer().text())
            .unwrap()
    });
    cx.simulate_input(" newer");
    update(&editor, cx, |view, _, cx| {
        view.saving = true;
        view.disk = view.disk.with_conflict();
        view.accept_saved(saved, cx);
        assert!(view.dirty());
        assert!(!view.saving && !view.disk.conflict());
        assert_eq!(view.buffer().text(), "saved newer");
        assert_eq!(view.document().unwrap().original().text, "saved");
    });
}

#[gpui::test]
fn unit_a_long_file_shapes_only_the_lines_on_screen(cx: &mut TestAppContext) {
    let text: String = (0..5_000).map(|line| format!("line {line}\n")).collect();
    let (_directory, _project, editor, cx) = file_editor(cx, &text);
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.lines.len(), 5_001, "every line keeps its offset");
        let shaped = view
            .lines
            .iter()
            .filter(|line| line.shaped.is_some())
            .count();
        assert!(shaped > 0 && shaped < 500, "{shaped} lines shaped");
        assert!(
            view.lines[0].shaped.is_some(),
            "the top of the file is on screen"
        );
        assert_eq!(view.lines[1].offset, "line 0\n".len());
    });
}

#[gpui::test]
fn a_file_keeps_home_and_end_on_its_lines(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, "first line\r\nsecond\n");
    update(&editor, cx, |view, _, cx| view.select(3..3, cx));
    cx.simulate_keystrokes("end");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.caret(), "first line".len(), "before the CR");
        assert_eq!(view.drawn_row(view.caret()), None, "files aren't wrapped");
    });
    cx.simulate_keystrokes("home");
    update(&editor, cx, |view, _, _| assert_eq!(view.caret(), 0));
}

#[gpui::test]
fn a_file_scrolls_sideways_to_a_caret_past_its_edge(cx: &mut TestAppContext) {
    let long = "let value = 1; ".repeat(400);
    let (_directory, _project, editor, cx) = file_editor(cx, &long);
    update(&editor, cx, |view, _, _| {
        assert_eq!(f32::from(view.scroll.offset().x), 0.);
    });
    cx.simulate_keystrokes("end");
    cx.run_until_parked();
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.caret(), long.len());
        assert!(
            f32::from(view.scroll.offset().x) < 0.,
            "the end of the long line is brought into view"
        );
    });
    cx.simulate_keystrokes("home");
    cx.run_until_parked();
    update(&editor, cx, |view, _, _| {
        assert_eq!(f32::from(view.scroll.offset().x), 0.);
    });
}

#[gpui::test]
fn files_are_never_wrapped(cx: &mut TestAppContext) {
    let long = "let value = 1; ".repeat(200);
    let (_directory, _project, editor, cx) = file_editor(cx, &long);
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.lines.len(), 1);
        assert_eq!(view.lines[0].rows, 1, "a file's long line scrolls sideways");
        assert!(view.lines[0].wrapped.is_none());
        assert_eq!(view.lines[0].row_ranges(), vec![0..long.len()]);
        assert_eq!(view.row_above_or_below(10, Vertical::Down), None);
    });
}

#[gpui::test]
fn regression_reloading_over_edits_keeps_them_one_undo_step_away(cx: &mut TestAppContext) {
    let (directory, project, editor, cx) = file_editor(cx, "before");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("unsaved");
    fs::write(directory.path().join("file.rs"), "from disk").unwrap();
    let disk = project.read_file(Path::new("file.rs")).unwrap();
    update(&editor, cx, |view, _, cx| view.reload_from_disk(disk, cx));
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), "from disk");
        assert!(!view.dirty() && !view.disk.conflict());
    });
    cx.simulate_keystrokes("ctrl-z");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), "unsaved");
        assert!(view.dirty());
    });
}

#[gpui::test]
fn regression_a_diverged_warning_survives_an_edit_until_a_reload(cx: &mut TestAppContext) {
    let (directory, project, editor, cx) = file_editor(cx, "before");
    fs::write(directory.path().join("other.rs"), "other").unwrap();
    let other = project.read_file(Path::new("other.rs")).unwrap();
    update(&editor, cx, |view, _, cx| view.accept_saved(other, cx));
    cx.simulate_input("!");
    update(&editor, cx, |view, _, _| {
        assert!(view.disk.diverged());
        assert!(
            view.error
                .as_deref()
                .is_some_and(|error| error.contains("Reload it"))
        );
    });
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 18:53:34.165017
//+ Revised: 	2026/11/23 18:53:34.165017
// -----------------------------------------------------------------------------

//! Tab: in a prompt it goes to the next control and Shift+Tab to the previous; in a file both
//! indent and stay.

use super::*;
use crate::controls::{ControlSpec, Controls};
use gpui::{AppContext, IntoElement, Render, prelude::*};

/// An editor between two buttons.
struct Between {
    controls: Controls,
    editor: Entity<TextEditor>,
    pressed: Vec<&'static str>,
}

impl Render for Between {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let button = |id: &'static str| {
            ControlSpec::new(id, &self.controls, cx)
                .text(id, move |view: &mut Self, _, _| view.pressed.push(id))
        };
        gpui::div()
            .size_full()
            .child(button("before"))
            .child(gpui::div().h(px(60.)).child(self.editor.clone()))
            .child(button("after"))
    }
}

/// `editor` between two buttons, with the keyboard in it.
fn between(
    editor: Entity<TextEditor>,
    cx: &mut TestAppContext,
) -> (Entity<Between>, &mut VisualTestContext) {
    let inner = editor.clone();
    let (view, cx) = cx.add_window_view(|_, _| Between {
        controls: Controls::default(),
        editor: inner,
        pressed: Vec::new(),
    });
    update(&editor, cx, |view, window, _| window.focus(&view.focus));
    cx.run_until_parked();
    (view, cx)
}

#[gpui::test]
fn regression_tab_and_shift_tab_leave_a_prompt(cx: &mut TestAppContext) {
    // Tab typed four spaces, so the keyboard could never get past the message box.
    let editor = cx.new(|cx| TextEditor::prompt("prompt", Default::default(), cx));
    let (view, cx) = between(editor.clone(), cx);
    cx.simulate_input("draft");
    cx.simulate_keystrokes("tab enter shift-tab shift-tab enter");
    view.read_with(cx, |view, _| assert_eq!(view.pressed, ["after", "before"]));
    cx.simulate_keystrokes("tab");
    update(&editor, cx, |view, window, _| {
        assert!(view.focus.is_focused(window), "and Tab comes back to it");
        assert_eq!(view.buffer().text(), "draft");
    });
}

#[gpui::test]
fn component_tab_and_shift_tab_indent_a_file(cx: &mut TestAppContext) {
    let directory = TempDir::new().unwrap();
    fs::write(
        directory.path().join("file.rs"),
        "one
two",
    )
    .unwrap();
    let project = Project::open(directory.path()).unwrap();
    let file = project.read_file(Path::new("file.rs")).unwrap();
    let editor = cx.new(|cx| TextEditor::file(file, Default::default(), cx));
    let (view, cx) = between(editor.clone(), cx);
    update(&editor, cx, |view, _, cx| view.select(0..7, cx));
    let indented = |cx: &mut VisualTestContext| {
        update(&editor, cx, |view, window, _| {
            assert!(view.focus.is_focused(window));
            view.buffer().text().to_owned()
        })
    };
    cx.simulate_keystrokes("tab");
    assert_eq!(
        indented(cx),
        "    one
    two"
    );
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(
        indented(cx),
        "one
two"
    );
    view.read_with(cx, |view, _| assert!(view.pressed.is_empty()));
}

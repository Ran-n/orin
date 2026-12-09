// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:28.835343
//+ Revised: 	2026/11/26 15:30:45.307483
// -----------------------------------------------------------------------------

//! The Files view as a component: a folder opens in the model, a file is asked to open, what an
//! empty or unread folder shows, and the tree from the keyboard.

mod place;
mod pressing;
mod scrolling;

use super::{EMPTY_FOLDER, Explorer, ExplorerEvent, LOADING, NOT_READ, TreeRow, keyboard::Step};
use crate::{
    controls::{ControlSpec, Controls, reveals_focus},
    project_model::{FolderState, ProjectModel},
    shared::Shared,
};
use gpui::{
    AppContext, Entity, InteractiveElement, ParentElement, ScrollHandle,
    StatefulInteractiveElement, Styled, TestAppContext, px,
};
use orin_process::background::Workers;
use orin_project::{Entry, Project, ProjectError};
use orin_settings::WorkspaceSettings;
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
};

/// A folder of the tree at `path`.
fn folder(path: &str) -> Entry {
    Entry {
        name: path.to_owned(),
        relative_path: PathBuf::from(path),
        is_dir: true,
    }
}

/// A file of the tree at `path`.
fn file(path: &str) -> Entry {
    Entry {
        is_dir: false,
        ..folder(path)
    }
}

#[gpui::test]
fn component_folders_toggle_and_files_are_asked_to_open(cx: &mut TestAppContext) {
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let (sender, _receiver) = crate::events::channel();
    let model = cx.new(|_| ProjectModel::new(shared.clone(), sender));
    let explorer =
        cx.new(|cx| Explorer::new(shared.clone(), Default::default(), model.clone(), cx));
    let asked = Rc::new(RefCell::new(Vec::new()));
    let seen = asked.clone();
    cx.update(|cx| {
        cx.subscribe(&explorer, move |_, event: &ExplorerEvent, _| {
            seen.borrow_mut().push(event.clone())
        })
        .detach()
    });
    explorer.update(cx, |explorer, cx| {
        explorer.open_entry(&folder("src"), cx);
        explorer.open_entry(&file("src/main.rs"), cx);
    });
    shared.read_with(cx, |shared, _| {
        assert_eq!(shared.settings.expanded_folders, vec![PathBuf::from("src")]);
    });
    assert_eq!(
        *asked.borrow(),
        [ExplorerEvent::Open(PathBuf::from("src/main.rs"))]
    );
}

/// A tree of `src` (open, holding `src/main.rs` and the open, empty `src/empty`), `unread` (open)
/// and `README.md`.
pub(super) fn tree(
    cx: &mut TestAppContext,
) -> (tempfile::TempDir, Entity<Explorer>, Entity<Shared>) {
    let root = tempfile::tempdir().unwrap();
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let (sender, _receiver) = crate::events::channel();
    let model = cx.new(|_| ProjectModel::new(shared.clone(), sender));
    shared.update(cx, |shared, _| {
        shared.settings.expanded_folders = ["src", "src/empty", "unread"].map(PathBuf::from).into();
    });
    model.update(cx, |model, _| {
        model.project = Some(Project::open(root.path()).unwrap());
        let top = vec![folder("src"), folder("unread"), file("README.md")];
        let src = vec![folder("src/empty"), file("src/main.rs")];
        model.entries = [("", top), ("src", src), ("src/empty", Vec::new())]
            .map(|(path, entries)| (PathBuf::from(path), entries))
            .into();
    });
    let explorer = cx.new(|cx| Explorer::new(shared.clone(), Default::default(), model, cx));
    (root, explorer, shared)
}

fn shown(explorer: &Explorer, cx: &gpui::App) -> Vec<String> {
    let name = |row: &TreeRow<&Entry>| match row {
        TreeRow::Entry(entry, _) => entry.relative_path.to_string_lossy().into_owned(),
        TreeRow::Note(text) | TreeRow::EntryNote(text, _) => (*text).to_owned(),
    };
    explorer.rows(cx).iter().map(name).collect()
}

#[gpui::test]
fn regression_an_open_folder_without_entries_says_why(cx: &mut TestAppContext) {
    // Both looked like a folder that hadn't opened.
    let (_root, explorer, _) = tree(cx);
    explorer.read_with(cx, |explorer, cx| {
        assert_eq!(
            shown(explorer, cx),
            [
                "src",
                "src/empty",
                EMPTY_FOLDER,
                "src/main.rs",
                "unread",
                NOT_READ,
                "README.md"
            ]
        );
    });
}

#[gpui::test]
fn component_a_folder_says_whether_it_is_being_read_or_could_not_be(cx: &mut TestAppContext) {
    let (_root, explorer, shared) = tree(cx);
    let model = explorer.read_with(cx, |explorer, _| explorer.project.clone());
    let note =
        |cx: &TestAppContext| explorer.read_with(cx, |explorer, cx| shown(explorer, cx)[5].clone());
    shared.update(cx, |shared, _| {
        shared.workers = Some(Workers::new(1, 1).unwrap());
    });
    model.update(cx, |model, cx| model.load_directory("unread".into(), cx));
    assert_eq!(note(cx), LOADING);
    let denied = ProjectError::Io {
        path: "unread".into(),
        source: std::io::ErrorKind::PermissionDenied.into(),
    };
    model.update(cx, |model, cx| {
        model.directory_listed("unread".into(), Err(denied), cx);
        let state = model.folder_state(Path::new("unread"));
        assert!(matches!(state, FolderState::Failed(_)), "{state:?}");
    });
    let failed = note(cx);
    assert!(![LOADING, NOT_READ].contains(&failed.as_str()), "{failed}");
}

#[gpui::test]
fn component_arrow_keys_walk_the_entries_past_the_notes(cx: &mut TestAppContext) {
    let (_root, explorer, _) = tree(cx);
    explorer.update(cx, |explorer, cx| {
        for (step, expected) in [
            (Step::Next, "src/empty"),
            (Step::Next, "src/main.rs"),
            (Step::Next, "unread"),
            (Step::Last, "README.md"),
            (Step::Next, "README.md"),
            (Step::Previous, "unread"),
            (Step::Inward, "unread"),
            (Step::First, "src"),
            (Step::Previous, "src"),
            (Step::Inward, "src/empty"),
            (Step::Next, "src/main.rs"),
            (Step::Outward, "src"),
        ] {
            explorer.step(step, cx);
            assert_eq!(
                explorer.cursor.as_deref(),
                Some(Path::new(expected)),
                "{step:?}"
            );
        }
    });
}

#[gpui::test]
fn component_left_closes_a_folder_and_right_opens_it(cx: &mut TestAppContext) {
    let (_root, explorer, shared) = tree(cx);
    let open = |cx: &TestAppContext| {
        shared.read_with(cx, |shared, _| {
            shared.settings.expanded_folders.contains(&"src".into())
        })
    };
    explorer.update(cx, |explorer, cx| explorer.step(Step::Outward, cx));
    assert!(!open(cx));
    explorer.update(cx, |explorer, cx| explorer.step(Step::Inward, cx));
    assert!(open(cx));
    explorer.update(cx, |explorer, cx| explorer.step(Step::Open, cx));
    assert!(!open(cx));
}

#[gpui::test]
fn component_the_keyboard_starts_on_the_open_file(cx: &mut TestAppContext) {
    let (_root, explorer, shared) = tree(cx);
    shared.update(cx, |shared, _| {
        shared.settings.selected_file = Some("src/main.rs".into());
    });
    explorer.update(cx, |explorer, cx| {
        explorer.step(Step::Next, cx);
        assert_eq!(explorer.cursor.as_deref(), Some(Path::new("unread")));
    });
}

#[gpui::test]
fn component_keys_reach_the_tree_while_it_has_the_keyboard(cx: &mut TestAppContext) {
    let (_root, explorer, _) = tree(cx);
    let held = explorer.clone();
    let (_, window) = cx.add_window_view(|_, _| Holder(held));
    let focus = explorer.read_with(window, |explorer, _| explorer.focus.clone());
    window.update(|window, _| window.focus(&focus));
    window.run_until_parked();
    window.simulate_keystrokes("down down");
    explorer.read_with(window, |explorer, _| {
        assert_eq!(explorer.cursor.as_deref(), Some(Path::new("src/main.rs")));
    });
}

#[gpui::test]
fn regression_tab_out_of_the_tree_brings_the_next_control_into_view(cx: &mut TestAppContext) {
    let (_root, explorer, _) = tree(cx);
    let held = explorer.clone();
    let (view, window) = cx.add_window_view(|_, _| TreeAndArea {
        explorer: held,
        controls: Default::default(),
        scroll: ScrollHandle::new(),
    });
    let focus = explorer.read_with(window, |explorer, _| explorer.focus.clone());
    window.update(|window, _| window.focus(&focus));
    window.run_until_parked();
    window.simulate_keystrokes("tab");
    view.read_with(window, |view, _| assert!(view.scroll.offset().y < px(0.)));
}

/// A window with the tree over a scrolling area, whose button is past its edge.
struct TreeAndArea {
    explorer: Entity<Explorer>,
    controls: Controls,
    scroll: ScrollHandle,
}

impl gpui::Render for TreeAndArea {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let area = gpui::div()
            .id("area")
            .h(px(60.))
            .w_full()
            .overflow_y_scroll();
        let button = ControlSpec::new("below", &self.controls, cx)
            .text("Below", |_: &mut Self, _, cx| cx.notify());
        gpui::div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.explorer.clone())
            .child(
                reveals_focus(area, &self.scroll)
                    .child(gpui::div().h(px(200.)).flex_shrink_0())
                    .child(button),
            )
    }
}

/// A window that shows only the tree.
pub(super) struct Holder(pub(super) Entity<Explorer>);

impl gpui::Render for Holder {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        gpui::div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.0.clone())
    }
}

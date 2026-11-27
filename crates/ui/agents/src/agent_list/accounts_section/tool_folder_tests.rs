// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:46.139341
//+ Revised: 	2026/11/25 19:51:03.735754
// -----------------------------------------------------------------------------

//! Settings › Accounts' tool folders: chosen with the picker, listed, and removed again.

use super::{AccountsEvent, AccountsSection};
use crate::{
    agent_list::{AgentList, AgentListParts},
    controls::Controls,
    folders::{Picked, testing},
    shared::Shared,
};
use gpui::{AppContext, Entity, TestAppContext, VisualTestContext, point, px, size};
use orin_agents::accounts::Environment;
use orin_process::launch::Discovery;
use orin_settings::{MAX_TOOL_DIRECTORIES, WorkspaceSettings};
use std::{cell::Cell, path::PathBuf, rc::Rc};

/// The section in a window, with the folders it starts from.
struct Section<'a> {
    shared: Entity<Shared>,
    controls: Controls,
    /// How many times the window was told a search path.
    told: Rc<Cell<usize>>,
    cx: &'a mut VisualTestContext,
}

fn section(folders: Vec<PathBuf>, cx: &mut TestAppContext) -> Section<'_> {
    let settings = WorkspaceSettings {
        tool_directories: folders,
        ..WorkspaceSettings::default()
    };
    let shared = cx.new(|_| Shared::new(settings, None));
    let controls = Controls::default();
    let (sender, _receiver) = crate::events::channel();
    let parts = AgentListParts {
        shared: shared.clone(),
        controls: controls.clone(),
        sender,
        providers: Vec::new(),
        environment: Environment::current(),
    };
    let list = cx.new(|_| AgentList::new(parts));
    let (accounts, cx) =
        cx.add_window_view(|_, cx| AccountsSection::new(list, Discovery::Skipped, cx));
    // Tall enough for a full list, so every button is on screen.
    cx.simulate_resize(size(px(900.), px(3_000.)));
    let told = Rc::new(Cell::new(0));
    let heard = told.clone();
    cx.update(|_, cx| {
        cx.subscribe(&accounts, move |_, event: &AccountsEvent, _| {
            heard.set(heard.get() + usize::from(matches!(event, AccountsEvent::ToolPath(_))));
        })
        .detach()
    });
    Section {
        shared,
        controls,
        told,
        cx,
    }
}

impl Section<'_> {
    fn folders(&self) -> Vec<PathBuf> {
        self.shared.read_with(self.cx, |shared, _| {
            shared.settings.tool_directories.clone()
        })
    }

    fn error(&self) -> Option<String> {
        self.shared
            .read_with(self.cx, |shared, _| shared.error.clone())
    }

    /// Draw the section, then click the control `id`.
    fn click(&mut self, id: &str) {
        self.cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear();
        });
        let control = self.controls.borrow()[id].clone();
        let middle = point(
            px(control.x + control.width / 2.),
            px(control.y + control.height / 2.),
        );
        self.cx.simulate_click(middle, gpui::Modifiers::default());
        self.cx.run_until_parked();
    }

    /// Click Add tool folder, and have the picker answer `picked`.
    fn pick(&mut self, picked: Picked) {
        self.cx.update(|_, cx| testing::install(picked, cx));
        self.click("agent-add-tool-folder");
    }
}

#[gpui::test]
fn component_a_picked_folder_is_listed_and_the_window_told(cx: &mut TestAppContext) {
    let mut section = section(Vec::new(), cx);
    section.pick(Ok(Some(PathBuf::from("/tools/new"))));
    assert_eq!(section.folders(), [PathBuf::from("/tools/new")]);
    assert_eq!(section.told.get(), 1);
}

#[gpui::test]
fn component_a_cancelled_picker_changes_nothing(cx: &mut TestAppContext) {
    let mut section = section(vec![PathBuf::from("/tools/0")], cx);
    section.pick(Ok(None));
    assert_eq!(section.folders(), [PathBuf::from("/tools/0")]);
    assert_eq!((section.told.get(), section.error()), (0, None));
}

#[gpui::test]
fn component_a_picker_that_fails_says_so(cx: &mut TestAppContext) {
    let mut section = section(Vec::new(), cx);
    section.pick(Err("no dialog service".into()));
    assert!(section.folders().is_empty());
    let shown = section.error().expect("the failure is shown");
    assert!(shown.contains("Try again"), "{shown}");
}

#[gpui::test]
fn component_only_the_removed_folder_goes(cx: &mut TestAppContext) {
    let mut section = section(vec!["/tools/0".into(), "/tools/1".into()], cx);
    section.click("agent-remove-tool-folder-0");
    assert_eq!(section.folders(), [PathBuf::from("/tools/1")]);
    assert_eq!(section.told.get(), 1, "its tools are no longer found");
}

#[gpui::test]
fn component_a_full_list_offers_no_more(cx: &mut TestAppContext) {
    let full = (0..MAX_TOOL_DIRECTORIES).map(|index| PathBuf::from(format!("/tools/{index}")));
    let mut section = section(full.collect(), cx);
    section.pick(Ok(Some(PathBuf::from("/tools/new"))));
    assert_eq!(section.folders().len(), MAX_TOOL_DIRECTORIES);
    let enabled = section.controls.borrow()["agent-add-tool-folder"].enabled;
    assert!(!enabled);
    assert_eq!(section.told.get(), 0);
}

#[gpui::test]
fn regression_a_folder_no_search_path_can_hold_is_refused(cx: &mut TestAppContext) {
    // Once listed, its name made the whole search path impossible, so no tool was found.
    let name = if cfg!(windows) {
        r#"/tools/a"b"#
    } else {
        "/tools/a:b"
    };
    let mut section = section(Vec::new(), cx);
    section.pick(Ok(Some(PathBuf::from(name))));
    assert!(section.folders().is_empty());
    let shown = section.error().expect("the refusal is shown");
    assert!(shown.contains("Choose another folder"), "{shown}");
    assert_eq!(section.told.get(), 0);
}

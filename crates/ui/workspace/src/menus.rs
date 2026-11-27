// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 08:39:25.884327
//+ Revised: 	2026/11/26 15:30:46.122183
// -----------------------------------------------------------------------------

//! Drop-down menus anchored under their button: the project, account, new-agent, region and
//! editor menus, an editor tab's right-click menu, and agent session options.
//!
//! A menu closes when a choice is made, when the pointer goes down anywhere outside it, or on
//! Escape. Up and Down move through its choices and Enter makes the highlighted one; closing it
//! gives the keyboard back to what had it.

mod account_menu;
mod agent_menu;
mod editor_menu;
mod entry;
mod keys;
mod option_menu;
mod overlay;
mod project_menu;
mod region_menu;
mod tab_menu;

use super::{
    agent_list::AgentList, controls::ControlBounds, regions::page_width, workspace::Workspace,
};
use gpui::{Context, FocusHandle, MouseDownEvent, ScrollHandle, Window};

pub use crate::shell_data::Menu;

/// An open menu and the button it hangs from.
#[derive(Clone, Debug)]
pub struct OpenMenu {
    pub menu: Menu,
    pub anchor: ControlBounds,
    /// What had the keyboard when the menu opened.
    previous: Option<FocusHandle>,
    /// The entry the arrow keys are on.
    highlighted: Option<usize>,
    /// Keeps the highlighted entry in view in a menu too long to show whole.
    scroll: ScrollHandle,
}

impl OpenMenu {
    fn highlighted(&self) -> Option<usize> {
        self.highlighted
    }
}

/// The open menu, and what becomes of the presses that follow a chosen row.
#[derive(Debug, Default)]
pub struct MenuState {
    pub open: Option<OpenMenu>,
    pub after_choice: AfterChoice,
}

/// What becomes of the presses that follow a chosen menu row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AfterChoice {
    #[default]
    Pass,
    /// The second press of a double click would act on what lay under the closed menu.
    SwallowRepeats,
}

/// A press on a menu's button: the menu, and the id of the control it hangs from.
#[derive(Clone, Debug)]
pub struct MenuPress<'a> {
    pub menu: Menu,
    pub anchor_id: &'a str,
}

impl<'a> MenuPress<'a> {
    pub fn new(menu: Menu, anchor_id: &'a str) -> Self {
        Self { menu, anchor_id }
    }
}

impl Workspace {
    /// Open the pressed menu under its button, or close it if it is already open.
    pub fn toggle_menu(&mut self, press: MenuPress, window: &mut Window, cx: &mut Context<Self>) {
        let MenuPress { menu, anchor_id } = press;
        if self
            .menu
            .open
            .as_ref()
            .is_some_and(|open| open.menu == menu)
        {
            self.close_menu(window, cx);
            return;
        }
        let Some(anchor) = self.anchor_bounds(anchor_id) else {
            return;
        };
        let open = OpenMenu {
            menu,
            anchor,
            previous: window.focused(cx).filter(|had| *had != self.menu_focus),
            highlighted: None,
            scroll: ScrollHandle::new(),
        };
        self.open_anchored(open, window, cx);
    }

    /// Keep the open menu under its button, where the frame just drawn put it: a resize or a
    /// change of layout moves the button. A move is drawn again at once.
    pub(crate) fn follow_menu_anchor(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.menu.open.as_mut() else {
            return;
        };
        let Some(now) = self.controls.borrow().get(&open.anchor.id).cloned() else {
            return;
        };
        if now != open.anchor {
            open.anchor = now;
            cx.notify();
        }
    }

    /// Close a menu whose subject is gone, such as an option the agent no longer offers, a session
    /// closed under it, or a tab closed by its key. Undrawn, it would still hold the keyboard's
    /// place, come back by itself if the option did, and a tab's Split would open its file again.
    pub(crate) fn close_vanished_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let gone = self.menu.open.as_ref().is_some_and(|open| {
            self.menu_entries(&open.menu, page_width(window), cx)
                .is_none()
        });
        if gone {
            tracing::debug!(target: "orin::desktop", "a menu whose option is gone was closed");
            cx.defer_in(window, |workspace, window, cx| {
                workspace.close_menu(window, cx)
            });
        }
    }

    /// Before anything else sees a press: one that repeats the click that chose a menu row goes
    /// no further, and a new click ends that.
    pub(crate) fn screen_repeat_press(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        if event.click_count <= 1 {
            self.menu.after_choice = AfterChoice::Pass;
        } else if self.menu.after_choice == AfterChoice::SwallowRepeats {
            tracing::debug!(target: "orin::desktop", "the rest of a menu row's double click was dropped");
            cx.stop_propagation();
        }
    }

    /// Where the control `anchor_id` is on screen; logs when it is not.
    fn anchor_bounds(&self, anchor_id: &str) -> Option<ControlBounds> {
        let anchor = self.controls.borrow().get(anchor_id).cloned();
        if anchor.is_none() {
            tracing::warn!(target: "orin::desktop", anchor_id, "menu button was not on screen");
        }
        anchor
    }

    fn open_anchored(&mut self, open: OpenMenu, window: &mut Window, cx: &mut Context<Self>) {
        if open.menu == Menu::Account {
            self.agent_list.update(cx, AgentList::check_accounts_once);
        }
        self.show_open_menu(Some(open.menu.clone()), cx);
        self.menu.open = Some(open);
        window.focus(&self.menu_focus);
        cx.notify();
    }

    pub fn close_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = self.menu.open.take() {
            self.show_open_menu(None, cx);
            window.focus(open.previous.as_ref().unwrap_or(&self.focus));
            cx.notify();
        }
    }
}

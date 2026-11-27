// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:19.762384
//+ Revised: 	2026/11/25 19:51:11.396967
// -----------------------------------------------------------------------------

//! Showing and hiding regions, wide review, the terminal and its dock, and stepping a region
//! left or right.

use super::{moving::step_order, page_width, strategy};
use crate::{shared::SharedAccess, workspace::Workspace};
use gpui::{App, Context, Window};
use orin_settings::{Page, RegionId, TerminalDock};

/// Region `id` moved one drawn place left (`by` -1) or right (+1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub id: RegionId,
    pub by: isize,
}

impl Workspace {
    /// Hide or show the layout's side region (Ctrl+B): the agents in Supervisor, the sidebar
    /// view in Workbench, nothing in Mission control. From a page, return to the regions and show it.
    pub fn toggle_agents(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(side) = strategy(self.settings(cx).layout.kind).side_region() {
            self.toggle_side(side, window, cx);
        }
    }

    /// Hide or show `id`, a region with a width of its own. One that stepped aside on a narrow
    /// window comes back instead, and another steps aside for it.
    pub fn toggle_side(&mut self, id: RegionId, window: &mut Window, cx: &mut Context<Self>) {
        let left = self.leave_page(window, cx);
        let drawn = self.region_drawn(id, window, cx);
        self.asked_region = None;
        self.edit_settings(cx, |settings| {
            let arrangement = settings.layout.arrangement_mut();
            if let Some(region) = arrangement.region_mut(id) {
                region.visible = left || !drawn;
                let wanted = region.visible.then_some(id);
                arrangement.prefer(wanted);
            }
        });
        self.changed(cx);
    }

    /// Whether the chosen layout places `id` at all.
    pub fn has_region(&self, id: RegionId, cx: &App) -> bool {
        self.settings(cx)
            .layout
            .arrangement()
            .regions()
            .contains(&id)
    }

    /// Hide or show the review region (Ctrl+Alt+B); hiding it also ends wide review, while
    /// documents that fill the window stay as they are. From a page, return to the regions and
    /// show it.
    pub fn toggle_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.has_region(RegionId::Review, cx) {
            return;
        }
        let left = self.leave_page(window, cx);
        let open = self.settings(cx).open_panels();
        self.edit_settings(cx, |settings| {
            if let Some(pane) = settings.layout.review_pane_mut() {
                if left {
                    pane.show_beside(open);
                } else {
                    pane.toggle_beside(open);
                }
            }
        });
        self.changed(cx);
    }

    /// Give the conversation's width to the review, or give it back (Ctrl+Shift+Enter).
    pub fn toggle_wide_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.has_region(RegionId::Review, cx) {
            return;
        }
        self.leave_page(window, cx);
        self.edit_settings(cx, |settings| {
            if let Some(pane) = settings.layout.review_pane_mut() {
                pane.toggle_wide();
            }
        });
        self.changed(cx);
    }

    /// Open or close the terminal (Ctrl+`); opening it puts the keyboard in the shell. From a
    /// page, return to the regions with it open.
    pub fn toggle_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let left = self.leave_page(window, cx);
        let open = left || !self.terminal_drawn(window, cx);
        self.edit_settings(cx, |settings| settings.layout.terminal_open = open);
        self.ask_for_terminal(cx);
        self.changed(cx);
        // Keys sent to a view that isn't drawn would reach nothing.
        if self.terminal_drawn(window, cx) {
            self.terminal
                .update(cx, |terminal, cx| terminal.focus(window, cx));
        }
    }

    /// On a window too narrow for every region, the others step aside for an open terminal.
    fn ask_for_terminal(&mut self, cx: &App) {
        let open = self.settings(cx).layout.terminal_open;
        self.asked_region = open.then_some(RegionId::Terminal);
    }

    /// Dock the terminal at the bottom or as a column, and show it there.
    pub fn set_terminal_dock(&mut self, dock: TerminalDock, cx: &mut Context<Self>) {
        self.edit_settings(cx, |settings| {
            settings.layout.arrangement_mut().set_terminal_dock(dock);
            settings.layout.terminal_open = true;
        });
        self.ask_for_terminal(cx);
        self.changed(cx);
    }

    /// Shows `id` when the layout hides it, by the one rule every view shares
    /// (`SharedAccess::show_region`), then saves.
    pub fn show_region(&mut self, id: RegionId, cx: &mut Context<Self>) {
        SharedAccess::show_region(self, id, cx);
        self.asked_region = (id == RegionId::Terminal).then_some(id);
        self.changed(cx);
    }

    /// The order after `step` in a window `width` logical pixels wide; the same order when the
    /// region is already at that end of those drawn.
    pub fn stepped_order(&self, step: Step, width: f32, cx: &App) -> Vec<RegionId> {
        let spans = self.region_spans(width, cx);
        let drawn: Vec<RegionId> = spans.iter().map(|span| span.id).collect();
        let order = self.settings(cx).layout.arrangement().order();
        step_order(order, &drawn, step.id, step.by)
    }

    pub fn step_region(&mut self, step: Step, window: &Window, cx: &mut Context<Self>) {
        let order = self.stepped_order(step, page_width(window), cx);
        self.set_order(order, cx);
    }

    /// A page closes when a region is toggled (to Welcome, which stays, without a project);
    /// whether one did.
    pub fn leave_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.close_menu(window, cx);
        let welcome_alone = self.settings(cx).page == Some(Page::Welcome)
            && self.project_model.read(cx).project.is_none();
        let leaving = self.settings(cx).page.is_some() && !welcome_alone;
        if leaving {
            self.settle_settings_page(cx);
            self.close_page(cx);
            // Whatever had the keyboard on the page is gone with it.
            window.focus(&self.focus);
        }
        leaving
    }

    /// Put away what the Settings page had open: its font list, and a key being recorded, which
    /// would otherwise take the next keys pressed outside the page.
    pub fn settle_settings_page(&self, cx: &mut Context<Self>) {
        self.settings_page.update(cx, |page, cx| {
            page.font_picker = None;
            page.keyboard.settle();
            cx.notify();
        });
    }
}

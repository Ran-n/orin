// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:11:28.830929
//+ Revised: 	2026/11/24 07:50:41.762093
// -----------------------------------------------------------------------------

//! A strip of tabs that scrolls once they no longer fit side by side, in the documents region,
//! Workbench's groups and agents column, and Mission control. What belongs to the strip as a whole (its … menu, the
//! button that starts an agent) is drawn beside it, so no number of tabs pushes that away.

use super::tab_look::TabState;
use gpui::{AnyElement, App, Bounds, Pixels, ScrollHandle, Window, div, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// The strips of the open files' tabs. Each strip's id is its key context too.
pub const DOCUMENT_TABS: &str = "document-tabs";
pub const FIRST_GROUP_TABS: &str = "editor-tabs";
pub const SECOND_GROUP_TABS: &str = "editor-tabs-2";

/// One tab of a strip.
pub struct StripTab {
    /// Tells the strip's tabs apart from one frame to the next.
    pub key: String,
    pub state: TabState,
    pub element: AnyElement,
}

/// Where a strip is scrolled to, and the open tab it last brought into view.
#[derive(Default)]
pub struct TabStrip {
    scroll: ScrollHandle,
    in_view: RefCell<Option<String>>,
    /// How wide the strip was last drawn.
    width: Rc<Cell<Pixels>>,
}

/// Every strip the window can show.
#[derive(Default)]
pub struct TabStrips {
    pub documents: TabStrip,
    pub first_group: TabStrip,
    pub second_group: TabStrip,
    pub mission: TabStrip,
    pub agents: TabStrip,
}

impl TabStrip {
    /// The tabs side by side in the room there is, scrolling past it.
    pub fn row(&self, id: &'static str, tabs: Vec<StripTab>) -> AnyElement {
        self.bring_open_into_view(&tabs);
        div()
            .on_children_prepainted(self.keep_open_in_view(&tabs))
            .id(id)
            .key_context(id)
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .overflow_x_scroll()
            .track_scroll(&self.scroll)
            .children(tabs.into_iter().map(|tab| tab.element))
            .into_any_element()
    }

    /// A tab that has just become the open one scrolls into view; after that the strip stays
    /// where the user scrolls it.
    fn bring_open_into_view(&self, tabs: &[StripTab]) {
        let open = tabs.iter().position(|tab| tab.state.is_open());
        let key = open.map(|index| tabs[index].key.clone());
        if key == *self.in_view.borrow() {
            return;
        }
        if let Some(index) = open {
            self.scroll.scroll_to_item(index);
        }
        self.in_view.replace(key);
    }

    /// A strip given another width (its buttons came or went) shows its whole open tab again:
    /// GPUI scrolls by the width of the frame before, so the new one is known a frame later.
    fn keep_open_in_view(
        &self,
        tabs: &[StripTab],
    ) -> impl Fn(Vec<Bounds<Pixels>>, &mut Window, &mut App) + 'static {
        let open = tabs.iter().position(|tab| tab.state.is_open());
        let (scroll, width) = (self.scroll.clone(), Rc::clone(&self.width));
        move |_, window, _| {
            let drawn = scroll.bounds().size.width;
            if width.replace(drawn) == drawn {
                return;
            }
            if let Some(index) = open {
                scroll.scroll_to_item(index);
                window.on_next_frame(|window, _| window.refresh());
            }
        }
    }
}

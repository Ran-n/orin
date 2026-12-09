/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:44.567274
+ Revised: 	2026/12/02 16:35:32.867258
*/

//! Draws the open menu above everything else, beside the button it hangs from.

use super::{
    Menu, OpenMenu,
    entry::{Entry, Highlight},
};
use crate::{
    CloseMenu,
    controls::{Availability, ControlBounds, measured},
    theme,
    workspace::Workspace,
};
use gpui::{
    AnyElement, Context, Corner, Div, KeyDownEvent, MouseDownEvent, Pixels, Point, SharedString,
    Stateful, Window, anchored, deferred, point, prelude::*, px, rgb,
};

/// The space between a menu and its button.
const GAP: f32 = 4.0;
/// The space kept between a menu and the window's edge.
const WINDOW_MARGIN: f32 = 8.0;
const MIN_WIDTH: f32 = 240.0;
const MAX_WIDTH: f32 = 380.0;
const MAX_HEIGHT: f32 = 460.0;
const RADIUS: f32 = 6.0;
const KEY_CONTEXT: &str = "Menu";

/// Where a menu opens: the corner pinned beside its button, that point, and the most height it
/// has.
struct Placement {
    corner: Corner,
    position: Point<Pixels>,
    room: f32,
}

/// Under its button, or above it when there is too little room below and more above: a menu
/// opened from the message box at the window's foot rises instead of running over the status
/// bar. Either way it stays inside the window, above the status bar. Menus near the window's
/// right edge hang from their button's right end; the others from its left end.
fn placement(open: &OpenMenu, window_height: f32) -> Placement {
    let ControlBounds {
        x,
        y,
        width,
        height,
        ..
    } = open.anchor;
    let floor = window_height - theme::metric(theme::STATUS_BAR_HEIGHT) - WINDOW_MARGIN;
    let below = y + height + GAP;
    let (room_below, room_above) = (floor - below, y - GAP - WINDOW_MARGIN);
    let rises = room_below < theme::metric(MAX_HEIGHT) && room_above > room_below;
    let from_right_end = hangs_from_right_end(&open.menu);
    let left = if from_right_end { x + width } else { x };
    let (top, room) = if rises {
        (y - GAP, room_above)
    } else {
        (below, room_below)
    };
    let corner = match (rises, from_right_end) {
        (true, true) => Corner::BottomRight,
        (true, false) => Corner::BottomLeft,
        (false, true) => Corner::TopRight,
        (false, false) => Corner::TopLeft,
    };
    Placement {
        corner,
        position: point(px(left), px(top)),
        room: room.max(0.),
    }
}

fn hangs_from_right_end(menu: &Menu) -> bool {
    matches!(
        menu,
        Menu::Editor | Menu::Account | Menu::Region(_) | Menu::History
    )
}

/// The id the menu's box is drawn with.
fn menu_id(menu: &Menu) -> String {
    match menu {
        Menu::Editor => "editor-menu".to_owned(),
        Menu::Account => "account-menu".to_owned(),
        Menu::Region(region) => format!("region-actions-{}", region.key()),
        Menu::Project => "project-menu".to_owned(),
        Menu::NewAgent => "new-agent-menu".to_owned(),
        Menu::History => "history-menu".to_owned(),
        Menu::AgentOption { option, .. } => format!("agent-option-menu-{option}"),
        Menu::Tab { .. } => "tab-menu".to_owned(),
        Menu::FileRow { .. } => "file-menu".to_owned(),
        Menu::AgentRow { .. } => "agent-row-menu".to_owned(),
    }
}

fn within(anchor: &ControlBounds, position: Point<Pixels>) -> bool {
    let (x, y) = (f32::from(position.x), f32::from(position.y));
    let across = x >= anchor.x && x <= anchor.x + anchor.width;
    let down = y >= anchor.y && y <= anchor.y + anchor.height;
    across && down
}

/// The menu's box, at most `room` logical pixels high; its list scrolls past that.
fn menu_box(id: &str, room: f32) -> Stateful<Div> {
    let colors = theme::colors();
    theme::column()
        .id(SharedString::from(id.to_owned()))
        .relative()
        .min_w(theme::scaled(MIN_WIDTH))
        .max_w(theme::scaled(MAX_WIDTH))
        .max_h(px(theme::metric(MAX_HEIGHT).min(room)))
        .overflow_y_scroll()
        .p_1()
        .rounded(theme::scaled(RADIUS))
        .border_1()
        .border_color(rgb(colors.border))
        .bg(rgb(colors.raised))
        .shadow_lg()
        .text_size(theme::scaled(theme::SMALL_TEXT))
}

impl Workspace {
    /// The open menu, drawn above everything else in `window`, when it is open there.
    pub fn menu_overlay(&self, window: &Window, cx: &Context<Self>) -> Option<AnyElement> {
        let open = self.menu.open.as_ref().filter(|open| open.is_in(window))?;
        let size = crate::layout::page_size(window);
        let entries = self.menu_entries(&open.menu, size.width, cx)?;
        let Placement {
            corner,
            position,
            room,
        } = placement(open, size.height);
        let id = menu_id(&open.menu);
        let panel = self
            .menu_panel(&id, (open.anchor.clone(), room), cx)
            .track_scroll(&open.scroll)
            .children(entries.into_iter().enumerate().map(|(index, entry)| {
                let highlight = Highlight::from(open.highlighted == Some(index));
                self.menu_entry(entry, highlight, cx)
            }))
            .child(measured(id, Availability::Enabled, &open.controls));
        let pinned = anchored()
            .position(position)
            .anchor(corner)
            .snap_to_window_with_margin(px(WINDOW_MARGIN))
            .child(panel);
        Some(deferred(pinned).with_priority(1).into_any_element())
    }

    /// `None` when the session an option menu belongs to is gone.
    pub(super) fn menu_entries(
        &self,
        menu: &Menu,
        width: f32,
        cx: &Context<Self>,
    ) -> Option<Vec<Entry>> {
        match menu {
            Menu::Editor => Some(self.editor_entries(cx)),
            Menu::Account => Some(self.account_entries(cx)),
            Menu::Project => Some(self.project_entries(cx)),
            Menu::NewAgent => Some(self.new_agent_entries(cx)),
            Menu::History => Some(self.history_entries(cx)),
            Menu::Region(id) => Some(self.region_entries(*id, width, cx)),
            Menu::AgentOption { session, option } => self.option_entries(*session, option, cx),
            Menu::Tab { group, path } => self.tab_entries(*group, path, cx),
            Menu::FileRow { path } => Some(self.file_row_entries(path, cx)),
            Menu::AgentRow { session, spot } => self.agent_row_entries(*session, *spot, cx),
        }
    }

    /// The menu's box: the arrow keys and Enter choose, and Escape or a press outside closes it.
    fn menu_panel(
        &self,
        id: &str,
        (anchor, room): (ControlBounds, f32),
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        menu_box(id, room)
            .key_context(KEY_CONTEXT)
            .track_focus(&self.menu_focus)
            .on_action(cx.listener(|view, _: &CloseMenu, window, cx| view.close_menu(window, cx)))
            .on_key_down(cx.listener(|view, event: &KeyDownEvent, window, cx| {
                view.press_menu_key(event, window, cx)
            }))
            .on_mouse_down_out(
                cx.listener(move |view, event: &MouseDownEvent, window, cx| {
                    // The menu's own button toggles it; anything else outside closes it.
                    if !within(&anchor, event.position) {
                        view.close_menu(window, cx);
                    }
                }),
            )
    }
}

#[cfg(test)]
mod tests;

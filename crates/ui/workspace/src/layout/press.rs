/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 18:47:34.995062
+ Revised: 	2026/12/02 16:35:32.041552
*/

//! Making the window's own rows, tabs and links work from the keyboard as they do from the
//! pointer: Tab reaches them, Enter or Space presses them, and a ring shows where the keyboard is
//! without moving anything.

use crate::{
    controls::{RING, pressable},
    theme,
    workspace::Workspace,
};
use gpui::{Context, Div, Stateful, Window, prelude::*, px, rgb};
use std::rc::Rc;

/// A row's padding at its left and right, in logical pixels at the default text size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowPadding {
    pub left: f32,
    pub right: f32,
}

impl RowPadding {
    /// What GPUI's `px_1`, `px_2` and `px_3` give.
    pub const ONE: Self = Self::both(4.0);
    pub const TWO: Self = Self::both(8.0);
    pub const THREE: Self = Self::both(12.0);

    const fn both(padding: f32) -> Self {
        Self {
            left: padding,
            right: padding,
        }
    }
}

/// `row` pressed by the pointer or the keyboard. Its padding gives way to the ring.
/// The right press that opens an agent tab's menu (Rename, Close), hanging from the tab.
pub fn agent_tab_menu(
    session: usize,
    anchor: String,
    cx: &Context<Workspace>,
) -> impl Fn(&gpui::MouseDownEvent, &mut Window, &mut gpui::App) + 'static {
    let menu = crate::menus::Menu::AgentRow {
        session,
        spot: crate::shell_data::RenameSpot::Tab,
    };
    cx.listener(move |view, _: &gpui::MouseDownEvent, window, cx| {
        cx.stop_propagation();
        view.toggle_menu(
            crate::menus::MenuPress::new(menu.clone(), &anchor),
            window,
            cx,
        );
    })
}

pub fn press_row(
    row: Stateful<Div>,
    padding: RowPadding,
    cx: &Context<Workspace>,
    action: impl Fn(&mut Workspace, &mut Window, &mut Context<Workspace>) + 'static,
) -> Stateful<Div> {
    let ring = theme::colors().text;
    let left = theme::scaled(padding.left) - px(RING);
    let right = theme::scaled(padding.right) - px(RING);
    pressable(row, ring, cx, Rc::new(action))
        .focus(move |style| style.border_2().border_color(rgb(ring)).pl(left).pr(right))
}

/// `card`, which has a border already, pressed by the pointer or the keyboard: the border itself
/// is the ring.
pub fn press_card(
    card: Stateful<Div>,
    cx: &Context<Workspace>,
    action: impl Fn(&mut Workspace, &mut Window, &mut Context<Workspace>) + 'static,
) -> Stateful<Div> {
    let ring = theme::colors().text;
    pressable(card, ring, cx, Rc::new(action)).focus(move |style| style.border_color(rgb(ring)))
}

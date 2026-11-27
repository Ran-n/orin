// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:25.793714
//+ Revised: 	2026/11/24 07:49:02.251693
// -----------------------------------------------------------------------------

//! Settings › Layout's cards: a small drawing of each layout in the theme's colours (shapes,
//! not pictures, so every theme matches), its name and one line about it.

use super::{
    selection::Selection,
    theme_card::{card_frame, choosable},
};
use crate::{
    controls::{Availability, measured},
    settings_page::SettingsPage,
    shared::SharedAccess,
    theme,
};
use gpui::{AnyElement, Context, Div, div, prelude::*, relative, rgb};
use orin_settings::LayoutKind;

/// One block of the drawing: its share of the width, and whether it is the main (flex) area.
type Block = (f32, Shade);

#[derive(Clone, Copy)]
enum Shade {
    Side,
    Main,
    /// Two stacked editor groups.
    Split,
    /// A grid of agent tiles.
    Grid,
}

/// The layout as it first opens: its blocks left to right (a terminal column last), and whether a
/// terminal drawer runs under them.
fn drawing(kind: LayoutKind) -> (&'static [Block], bool) {
    match kind {
        LayoutKind::Supervisor => (
            &[
                (0.18, Shade::Side),
                (0.4, Shade::Main),
                (0.26, Shade::Side),
                (0.16, Shade::Side),
            ],
            false,
        ),
        LayoutKind::Workbench => (
            &[
                (0.18, Shade::Side),
                (0.42, Shade::Split),
                (0.25, Shade::Main),
                (0.15, Shade::Side),
            ],
            false,
        ),
        LayoutKind::MissionControl => (&[(1.0, Shade::Grid)], true),
    }
}

/// A block's fill: a rounded panel in `color`, taking the space its column gives it.
fn fill(color: u32) -> Div {
    div().flex_1().rounded(theme::scaled(2.)).bg(rgb(color))
}

/// One row of two tiles, as the grid layout draws its agents.
fn tile_row() -> Div {
    let colors = theme::colors();
    div()
        .flex()
        .flex_1()
        .gap(theme::scaled(2.))
        .child(fill(colors.raised))
        .child(fill(colors.raised))
}

fn block(share: f32, shade: Shade) -> Div {
    let colors = theme::colors();
    let column = theme::column()
        .h_full()
        .w(relative(share))
        .gap(theme::scaled(2.));
    match shade {
        Shade::Side => column.child(fill(colors.panel)),
        Shade::Main => column.child(fill(colors.raised)),
        Shade::Split => column.child(fill(colors.raised)).child(fill(colors.raised)),
        Shade::Grid => column.child(tile_row()).child(tile_row()),
    }
}

/// The blocks left to right, each taking its share of the width.
fn blocks_row(blocks: &[Block]) -> Div {
    div()
        .flex()
        .flex_1()
        .gap(theme::scaled(2.))
        .children(blocks.iter().map(|(share, shade)| block(*share, *shade)))
}

/// The terminal drawer under the blocks, for the layouts that have one.
fn drawer_strip() -> Div {
    let colors = theme::colors();
    div()
        .h(theme::scaled(10.))
        .rounded(theme::scaled(2.))
        .bg(rgb(colors.panel))
}

fn preview(kind: LayoutKind) -> Div {
    let colors = theme::colors();
    let (blocks, drawer) = drawing(kind);
    theme::column()
        .h(theme::scaled(62.))
        .p(theme::scaled(3.))
        .gap(theme::scaled(2.))
        .rounded(theme::scaled(theme::RADIUS))
        .bg(rgb(colors.background))
        .border_1()
        .border_color(rgb(colors.border))
        .child(blocks_row(blocks))
        .children(drawer.then(drawer_strip))
}

/// The layout's one line about what it is for, in the muted small text.
fn summary(kind: LayoutKind) -> Div {
    div()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().muted))
        .whitespace_normal()
        .child(kind.summary())
}

impl SettingsPage {
    pub(super) fn layout_card(&self, kind: LayoutKind, cx: &Context<Self>) -> AnyElement {
        let colors = theme::colors();
        let selection = Selection::from(self.settings(cx).layout.kind == kind);
        let id = format!("layout-{}", kind.key());
        let card = card_frame(&id, selection)
            .w(theme::scaled(200.))
            .child(preview(kind))
            .child(div().text_color(rgb(colors.text)).child(kind.title()))
            .child(summary(kind))
            .child(measured(id, !self.closing(cx), &self.controls));
        choosable(
            card,
            Availability::from(!self.closing(cx)),
            move |view, cx| view.choose_layout(kind, cx),
            cx,
        )
        .into_any_element()
    }

    /// Switch to `kind` at once; each layout keeps its own regions, so switching back restores them.
    pub fn choose_layout(&mut self, kind: LayoutKind, cx: &mut Context<Self>) {
        if self.settings(cx).layout.kind != kind {
            self.edit_settings(cx, |settings| settings.layout.kind = kind);
            self.changed(cx);
        }
    }
}

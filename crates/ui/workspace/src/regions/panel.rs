// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:19.366222
//+ Revised: 	2026/11/25 19:51:11.228649
// -----------------------------------------------------------------------------

//! One region: a header (the grip that moves it, what the region puts there, and its … menu)
//! above the region's content.

use super::{moving::HeaderPress, resolve::Span};
use crate::{
    assets::Icon,
    controls::{Availability, ControlSpec, Emphasis, hint, icon, measured},
    menus::{Menu, MenuPress},
    shared::SharedAccess,
    theme,
    workspace::Workspace,
};
use gpui::{
    AnyElement, App, Context, CursorStyle, Div, IntoElement, MouseButton, MouseDownEvent,
    SharedString, Stateful, Window, div, prelude::*, px, rgb,
};
use orin_settings::RegionId;

/// Width of the grip at the start of each header.
const GRIP_WIDTH: f32 = 18.0;

/// What a region shows: its header's contents, its body, and whether it sits on the panel ground.
pub struct RegionParts {
    pub header: Vec<AnyElement>,
    pub body: AnyElement,
    pub panel_ground: bool,
}

/// How wide a region's panel is: it fills the room it is given, or keeps its span's width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PanelWidth {
    Fill,
    Span,
}

/// Whether a region is being moved by its header now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Motion {
    Moving,
    Still,
}

/// The id of a region's … button, which its menu hangs from.
pub fn menu_button_id(id: RegionId) -> String {
    format!("region-menu-{}", id.key())
}

/// The id region `id` is measured under.
pub(super) fn frame_id(id: RegionId) -> String {
    format!("region-{}", id.key())
}

/// A region's body, filling the height its header leaves.
pub(super) fn region_body(body: AnyElement) -> Div {
    div().flex().flex_col().flex_1().min_h_0().child(body)
}

/// Panels sit on the panel ground; the others on the window's background.
fn ground_color(parts: &RegionParts) -> u32 {
    let colors = theme::colors();
    if parts.panel_ground {
        colors.panel
    } else {
        colors.background
    }
}

/// The grip is closed while its region moves, and open otherwise.
fn grip_cursor(motion: Motion) -> CursorStyle {
    match motion {
        Motion::Moving => CursorStyle::ClosedHand,
        Motion::Still => CursorStyle::OpenHand,
    }
}

/// The grip is drawn in the accent colour while its region moves.
fn grip_color(motion: Motion) -> u32 {
    let colors = theme::colors();
    match motion {
        Motion::Moving => colors.accent,
        Motion::Still => colors.faint,
    }
}

/// The press that starts moving region `id` from its header.
fn press_header_listener(
    id: RegionId,
    cx: &Context<Workspace>,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |view, event: &MouseDownEvent, window, cx| {
        let press = HeaderPress {
            id,
            x: event.position.x.into(),
        };
        view.press_header(press, window, cx)
    })
}

impl Workspace {
    /// The region placed at `span`, as wide as `width` says.
    pub(super) fn region_panel(
        &self,
        span: Span,
        width: PanelWidth,
        cx: &Context<Self>,
    ) -> AnyElement {
        let id = span.id;
        let parts = self.region_parts(id, span.width, cx);
        let ground = ground_color(&parts);
        let panel = theme::column()
            .relative()
            .h_full()
            .overflow_hidden()
            .bg(rgb(ground))
            .child(self.region_header(id, parts.header, cx))
            .child(region_body(parts.body))
            .child(self.region_frame(id));
        match width {
            PanelWidth::Fill => panel.flex_1().min_w_0(),
            PanelWidth::Span => panel.w(px(span.width)).flex_shrink_0(),
        }
        .into_any_element()
    }

    /// The measured frame of region `id`, which the test driver finds by its id.
    pub(super) fn region_frame(&self, id: RegionId) -> impl IntoElement {
        measured(frame_id(id), Availability::Enabled, &self.controls)
    }

    fn motion(&self, id: RegionId) -> Motion {
        let moving = self
            .moving
            .as_ref()
            .is_some_and(|moving| moving.id == id && moving.started());
        if moving {
            Motion::Moving
        } else {
            Motion::Still
        }
    }

    pub(super) fn region_header(
        &self,
        id: RegionId,
        contents: Vec<AnyElement>,
        cx: &Context<Self>,
    ) -> Div {
        let colors = theme::colors();
        let motion = self.motion(id);
        let moving = motion == Motion::Moving;
        theme::row()
            .h(theme::scaled(theme::HEADER_HEIGHT))
            .flex_shrink_0()
            .pr_1()
            .gap_1()
            .border_b_1()
            .border_color(rgb(if moving { colors.accent } else { colors.border }))
            .when(moving, |header| header.bg(rgb(colors.active)))
            .child(self.grip(id, motion, cx))
            .child(theme::row().flex_1().min_w_0().gap_1().children(contents))
            .child(self.region_menu_button(id, cx))
    }

    /// The handle that moves the region when dragged.
    fn grip(&self, id: RegionId, motion: Motion, cx: &Context<Self>) -> Stateful<Div> {
        let handle_id = format!("move-{}", id.key());
        div()
            .id(SharedString::from(handle_id.clone()))
            .relative()
            .w(theme::scaled(GRIP_WIDTH))
            .h_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .cursor(grip_cursor(motion))
            .tooltip(hint(format!("Drag to move {}", id.title())))
            .child(icon(Icon::Grip, grip_color(motion)))
            .child(measured(handle_id, !self.closing(cx), &self.controls))
            .when(!self.closing(cx), |grip| {
                grip.on_mouse_down(MouseButton::Left, press_header_listener(id, cx))
            })
    }

    fn region_menu_button(&self, id: RegionId, cx: &Context<Self>) -> AnyElement {
        let anchor = menu_button_id(id);
        let control = anchor.clone();
        ControlSpec::new(control, &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(Emphasis::Ghost)
            .tooltip(format!("{} actions", id.title()))
            .icon(Icon::More, move |view, window, cx| {
                view.toggle_menu(MenuPress::new(Menu::Region(id), &anchor), window, cx)
            })
    }
}

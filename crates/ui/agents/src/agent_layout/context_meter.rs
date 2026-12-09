/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:24:31.695095
+ Revised: 	2026/12/02 16:35:26.909632
*/

//! The context meter beside Send: a small ring filled clockwise by how much of the agent's context
//! is used, and the percentage, once it passes Settings › Agents › Show context use from. Its
//! colour warns as the context fills; its tooltip gives the tokens, the cost so far, and the
//! agent's `/compact` when it offers one. Agents that report no usage show none.
//!
//! Doesn't own: reading the usage reports (`orin_agents` `updates/usage.rs`) or the threshold's
//! choice (Settings › Agents).

use crate::{
    agent_view::AgentView,
    controls::{Availability, hint, measured},
    theme,
};
use gpui::{
    App, Bounds, Context, Div, Hsla, PathBuilder, Pixels, Point, SharedString, Stateful, canvas,
    point, prelude::*, px, rgb,
};
use orin_agents::ContextUsage;
use orin_settings::ContextFrom;
use std::{f32::consts::PI, rc::Rc};
pub use words::tooltip;

#[cfg(all(test, feature = "test-support"))]
mod component_tests;
#[cfg(test)]
mod tests;
mod words;

/// The meter's control id, which the tests and the driver find it by.
pub const CONTEXT_METER: &str = "context-meter";
/// The ring's diameter and line width.
const RING_SIZE: f32 = 14.0;
const RING_WIDTH: f32 = 2.0;
/// From these fills the meter warns, then alarms.
const WARNING_FROM: u64 = 80;
const ERROR_FROM: u64 = 95;

/// Reads Settings › Agents' threshold when the meter is drawn.
pub type MeterSetting = Rc<dyn Fn(&App) -> ContextFrom>;

/// The default threshold, for views made without the settings (tests, chats' first frame).
pub fn default_setting() -> MeterSetting {
    Rc::new(|_| ContextFrom::default())
}

/// How alarming the meter looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Muted,
    Warning,
    Error,
}

/// The tone for a context `percent` full.
pub fn tone(percent: u64) -> Tone {
    match percent {
        _ if percent >= ERROR_FROM => Tone::Error,
        _ if percent >= WARNING_FROM => Tone::Warning,
        _ => Tone::Muted,
    }
}

/// The reading to show, when there is one past the threshold.
pub fn shown(usage: Option<&ContextUsage>, from: ContextFrom) -> Option<&ContextUsage> {
    usage.filter(|usage| from.shows(usage.percent()))
}

impl AgentView {
    /// The meter, while the agent has reported a usage past the threshold.
    pub(super) fn context_meter(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let usage = shown(self.snapshot.usage.as_ref(), (self.meter_from)(cx))?;
        let percent = usage.percent();
        let colors = theme::colors();
        let color = match tone(percent) {
            Tone::Muted => colors.muted,
            Tone::Warning => colors.warning,
            Tone::Error => colors.error,
        };
        let fill = (percent.min(100) as f32) / 100.;
        Some(
            theme::row()
                .id(SharedString::from(CONTEXT_METER))
                .relative()
                .flex_shrink_0()
                .gap_1()
                .tooltip(hint(tooltip(usage, &self.snapshot.commands)))
                .text_size(theme::scaled(theme::TINY_TEXT))
                .text_color(rgb(color))
                .child(ring(fill, rgb(colors.border).into(), rgb(color).into()))
                .child(format!("{percent}%"))
                .child(measured(
                    CONTEXT_METER,
                    Availability::Enabled,
                    &self.controls,
                )),
        )
    }
}

/// The ring: a full circle in `track`, and the share `fill` of it in `color`, clockwise from the
/// top.
fn ring(fill: f32, track: Hsla, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            if let Some(path) = arc(bounds, 1.) {
                window.paint_path(path, track);
            }
            if let Some(path) = arc(bounds, fill) {
                window.paint_path(path, color);
            }
        },
    )
    .size(theme::scaled(RING_SIZE))
    .flex_shrink_0()
}

/// The stroked arc from the top, clockwise, over `fill` of the circle inside `bounds`; `None`
/// for an empty one. Drawn in two halves past the half, so a full ring still closes.
fn arc(bounds: Bounds<Pixels>, fill: f32) -> Option<gpui::Path<Pixels>> {
    if fill <= 0. {
        return None;
    }
    let width = theme::scaled(RING_WIDTH);
    let radius = (bounds.size.width.min(bounds.size.height) - width) / 2.;
    let center = bounds.center();
    let at = |turn: f32| on_circle(center, radius, turn);
    let radii = point(radius, radius);
    let mut path = PathBuilder::stroke(width);
    path.move_to(at(0.));
    if fill > 0.5 {
        path.arc_to(radii, px(0.), false, true, at(0.5));
    }
    path.arc_to(radii, px(0.), false, true, at(fill.min(0.9999)));
    match path.build() {
        Ok(path) => Some(path),
        Err(error) => {
            tracing::warn!(target: "orin::agents", %error, "context meter ring could not be drawn");
            None
        }
    }
}

/// The point `turn` of the way round the circle, clockwise from the top.
fn on_circle(center: Point<Pixels>, radius: Pixels, turn: f32) -> Point<Pixels> {
    let angle = turn * 2. * PI;
    point(
        center.x + radius * angle.sin(),
        center.y - radius * angle.cos(),
    )
}

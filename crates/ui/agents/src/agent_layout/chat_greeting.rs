/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 06:12:53.103205
+ Revised: 	2026/12/02 16:35:26.858059
*/

//! What an empty chat shows before anything is said: Orin's mascot, "Ask Orin anything", and a
//! line on where it works and that it asks before changing a file. A project's conversation says
//! to give the agent a task instead.

use crate::{agent_view::AgentView, assets, theme};
use gpui::{Div, FontWeight, div, img, prelude::*, px, rgb};

const ASK: &str = "Ask Orin anything";
const NOTE: &str = "This chat belongs to no project. Orin works in a scratch folder of its own and asks before it changes any file.";
const MASCOT_SIZE: f32 = 48.0;
/// The space above the greeting, so it sits in the upper third of the window, not in its corner.
const GREETING_TOP: f32 = 96.0;
/// The widest the note runs before it wraps, in logical pixels.
const NOTE_WIDTH: f32 = 360.0;
/// The mascot is drawn from an image twice its size, sharp at up to 200 %.
const MASCOT_DETAIL: f32 = 2.0;

/// How an empty conversation greets: as a project's agent, or as a chat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Greeting {
    #[default]
    Task,
    Chat,
}

impl AgentView {
    /// The chat's greeting, centred under the window's title bar.
    pub(super) fn chat_greeting(&self) -> Div {
        let colors = theme::colors();
        let pixels = (theme::metric(MASCOT_SIZE) * MASCOT_DETAIL).round() as u32;
        let ask = div()
            .text_size(theme::scaled(theme::HEADING_TEXT))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(colors.text))
            .child(ASK);
        let note = div()
            .max_w(theme::scaled(NOTE_WIDTH))
            .text_center()
            .whitespace_normal()
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(colors.muted))
            .child(NOTE);
        theme::column()
            .w_full()
            .items_center()
            .gap(px(8.))
            .pt(theme::scaled(GREETING_TOP))
            .child(img(assets::mascot(pixels)).size(theme::scaled(MASCOT_SIZE)))
            .child(ask)
            .child(note)
    }
}

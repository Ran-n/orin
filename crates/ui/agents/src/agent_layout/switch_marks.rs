/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:52.130238
+ Revised: 	2026/12/27 04:03:56.316289
*/

//! What the conversation shows of a move to another engine: the line where it moved, muted and
//! centred between two rules with its time, and, when a move failed, the reason with Retry.
//!
//! Doesn't own: the move itself (`agent_view/switching.rs`) or the "Switching to …" status in
//! the message box (`composer.rs`).

use super::{error_strip, timeline::local_time};
use crate::{
    agent_view::AgentView,
    assets::Icon,
    controls::{ControlSpec, Emphasis},
    texts::conversation as texts,
    theme,
};
use gpui::{AnyElement, Context, Div, div, prelude::*, px, rgb};
use orin_agents::AgentMessage;

/// The control id of Retry beside a failed switch.
pub const RETRY_SWITCH: &str = "agent-switch-retry";

/// "Switched to GPT-5 · ChatGPT · 9:40 AM", across the conversation between two thin rules.
pub fn switch_marker(message: &AgentMessage) -> AnyElement {
    let colors = theme::colors();
    let time = message.started.and_then(local_time);
    let words = match time {
        Some(time) => format!("{} · {time}", message.text),
        None => message.text.clone(),
    };
    theme::row()
        .w_full()
        .mt_3()
        .mb_1()
        .gap_2()
        .items_center()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(colors.muted))
        .child(rule())
        .child(
            div()
                .flex_shrink()
                .min_w_0()
                .whitespace_normal()
                .child(words),
        )
        .child(rule())
        .into_any_element()
}

/// One of the thin rules either side of the marker's words.
fn rule() -> Div {
    div()
        .flex_1()
        .min_w(px(12.))
        .h(px(1.))
        .bg(rgb(theme::colors().border))
}

impl AgentView {
    /// Why the conversation couldn't move to another engine, with Retry, above the message box.
    pub(super) fn switch_failure_strip(&self, cx: &Context<Self>) -> Option<Div> {
        let reason = self.switch_failure()?;
        let retry = ControlSpec::new(RETRY_SWITCH, &self.controls, cx)
            .emphasis(Emphasis::Normal)
            .tooltip(texts::about_retry())
            .icon_text(Icon::Refresh, texts::retry(), |view, _, cx| {
                view.retry_switch(cx)
            });
        Some(error_strip(reason.to_owned()).child(div().flex_shrink_0().child(retry)))
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.348405
+ Revised: 	2026/12/02 16:35:20.348405
*/

//! The message pinned above its reply: while the top of the conversation is inside a turn whose
//! message has scrolled out above, a copy of that message, cut to two lines, covers the top of the
//! list; a click scrolls back to the message itself.
//!
//! Doesn't own: whether it pins at all (Settings › Agents) or the list's scrolling
//! (`agent_view/transcript.rs`).

use super::rows::Row;
use crate::{
    agent_view::AgentView,
    controls::{Availability, measured},
    theme,
};
use gpui::{AnyElement, Context, ListOffset, MouseButton, div, prelude::*, px, rgb};
use orin_settings::PinPrompt;

/// The pinned box, as the controls list names it.
pub const PINNED_ID: &str = "conversation-pinned-message";

/// The row of the user message to pin when the list's top row is `top`: the nearest message
/// above it, while the top row isn't a message itself. `None` above the first message.
pub fn pinned_row(rows: &[Row], top: usize) -> Option<usize> {
    if matches!(rows.get(top), Some(Row::User(_)) | None) {
        return None;
    }
    rows[..top]
        .iter()
        .rposition(|row| matches!(row, Row::User(_)))
}

impl AgentView {
    /// The row pinned now, when Settings › Agents pin messages.
    pub fn pinned_now(&self) -> Option<usize> {
        self.pinned_at(self.list.logical_scroll_top().item_ix)
    }

    /// The row pinned while the list's top row is `top`, when Settings › Agents pin messages. A
    /// scroll handler passes the top it was told, since the list can't be read while it scrolls.
    pub fn pinned_at(&self, top: usize) -> Option<usize> {
        if self.chat.pin_prompt != PinPrompt::Pin {
            return None;
        }
        pinned_row(&self.rows, top)
    }

    /// The pinned copy of the message whose turn is in view, over the top of the list.
    pub(super) fn pinned_message(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let row = self.pinned_now()?;
        let Row::User(message) = self.rows.get(row)? else {
            return None;
        };
        let text = self.snapshot.messages.get(*message)?.text.clone();
        let colors = theme::colors();
        let pinned = div()
            .id(PINNED_ID)
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .px(theme::scaled(16.))
            .py_1()
            .bg(rgb(colors.raised))
            .border_b(px(1.))
            .border_color(rgb(colors.border))
            .cursor_pointer()
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(colors.text))
            .child(div().line_clamp(2).text_ellipsis().child(text))
            .child(measured(PINNED_ID, Availability::Enabled, &self.controls))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |view, _, _, cx| {
                    cx.stop_propagation();
                    view.list.scroll_to(ListOffset {
                        item_ix: row,
                        offset_in_item: px(0.),
                    });
                    view.reading.pinned = None;
                    cx.notify();
                }),
            );
        Some(pinned.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::pinned_row;
    use crate::agent_layout::rows::Row;

    fn turns() -> Vec<Row> {
        vec![
            Row::User(0),
            Row::Reply {
                message: 1,
                block: 0,
            },
            Row::Reply {
                message: 1,
                block: 1,
            },
            Row::User(2),
            Row::Reply {
                message: 3,
                block: 0,
            },
        ]
    }

    #[test]
    fn unit_the_message_above_the_reply_in_view_is_pinned() {
        assert_eq!(pinned_row(&turns(), 2), Some(0));
        assert_eq!(pinned_row(&turns(), 4), Some(3));
    }

    #[test]
    fn unit_nothing_is_pinned_while_the_message_itself_is_at_the_top() {
        assert_eq!(pinned_row(&turns(), 0), None);
        assert_eq!(pinned_row(&turns(), 3), None);
    }

    #[test]
    fn unit_nothing_is_pinned_above_the_first_message() {
        let rows = vec![Row::Notice(0), Row::User(1)];
        assert_eq!(pinned_row(&rows, 0), None);
        assert_eq!(pinned_row(&[], 0), None);
    }
}

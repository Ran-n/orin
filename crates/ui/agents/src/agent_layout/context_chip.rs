/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:04:11.199629
+ Revised: 	2026/12/27 04:04:11.199629
*/

//! The chip above the draft that shows what goes with the next message besides its text: the
//! open file's icon and name, "lines 5–10" when lines are selected, and an × that leaves it out of
//! that message. A selection too long to send is said beside it.

use crate::{
    agent_view::{AgentView, context::SentContext},
    assets::Icon,
    controls::{Availability, ControlSpec, hint, icon, measured},
    file_icons::file_icon,
    texts::message_box as texts,
    theme,
};
use gpui::{AnyElement, Context, Div, SharedString, Stateful, div, prelude::*, rgb};

/// The chip's control id, which the tests and the driver find it by.
pub const CONTEXT_CHIP: &str = "context-chip";
const CHIP_RADIUS: f32 = 6.0;
impl AgentView {
    /// The chip, while something goes with the next message.
    pub(super) fn context_chip(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let context = self.sent_context(cx)?;
        let colors = theme::colors();
        let name = short_name(&context);
        let remove = ControlSpec::new("context-chip-remove", &self.controls, cx)
            .tooltip(texts::leave_out(name))
            .icon(Icon::Close, |view, _, cx| view.leave_out_open_document(cx));
        let chip = theme::row()
            .flex_shrink_0()
            .gap_1()
            .pl_2()
            .rounded(theme::scaled(CHIP_RADIUS))
            .border_1()
            .border_color(rgb(colors.border))
            .bg(rgb(colors.raised))
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .child(self.chip_label(&context))
            .child(remove);
        Some(
            theme::row()
                .gap_2()
                .child(chip)
                .children(too_long_note(&context))
                .into_any_element(),
        )
    }

    /// The file's icon, name and lines, measured on their own so the × beside them is a control
    /// apart; its tooltip is the file's path.
    fn chip_label(&self, context: &SentContext) -> Stateful<Div> {
        let colors = theme::colors();
        let name = short_name(context);
        let (glyph, color) = file_icon(name);
        let lines = context.selection.as_ref().map(|(lines, _)| lines.label());
        theme::row()
            .id(SharedString::from(CONTEXT_CHIP))
            .relative()
            .gap_1()
            .tooltip(hint(context.name.clone()))
            .child(icon(glyph, color))
            .child(div().text_color(rgb(colors.text)).child(name.to_owned()))
            .children(lines.map(|lines| div().text_color(rgb(colors.muted)).child(lines)))
            .child(measured(
                CONTEXT_CHIP,
                Availability::Enabled,
                &self.controls,
            ))
    }
}

/// The open file's name without its folder.
fn short_name(context: &SentContext) -> &str {
    context.name.rsplit('/').next().unwrap_or(&context.name)
}

/// What the box says when only the selection's line numbers go.
fn too_long_note(context: &SentContext) -> Option<Div> {
    context.too_long().then(|| {
        theme::clipped(texts::selection_too_long())
            .text_size(theme::scaled(theme::TINY_TEXT))
            .text_color(rgb(theme::colors().muted))
    })
}

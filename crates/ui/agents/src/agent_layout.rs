/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/12 08:39:25.884327
+ Revised: 	2026/12/27 04:03:54.274908
*/

//! One agent's conversation: what was said and done in the order it happened, the decisions
//! the agent is waiting on, and the message box.

mod attachments;
mod chat_greeting;
pub(crate) mod command_menu;
mod composer;
pub(crate) mod context_chip;
pub mod context_meter;
mod conversation;
pub mod day_line;
mod diff_block;
pub mod diff_decision;
mod links;
mod mention_menu;
pub mod pinned;
mod press;
pub(crate) mod queued;
mod reasoning;
pub(crate) mod rows;
pub mod steps_line;
pub(crate) mod switch_marks;
#[cfg(test)]
mod tests;
mod timeline;
mod tool_block;
mod tool_run;
mod tool_words;

pub use chat_greeting::Greeting;

use super::{
    agent_view::{AgentAction, AgentView},
    assets::Icon,
    controls::icon,
    markdown_view::{LinkOpener, Links, link_outside_project, link_unopenable},
    theme,
};
use gpui::{Context, Div, Window, div, prelude::*, rgb};
use links::{ReplyLink, reply_link};

/// An icon beside wrapped text sits a little lower to line up with its first line.
const ICON_OFFSET: f32 = 2.0;

impl Render for AgentView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Before this frame draws its pictures, so only those it draws stay decoded.
        self.pictures.release_undrawn(window, cx);
        let error = self.shown_error().map(str::to_owned);
        theme::column()
            .size_full()
            .child(self.conversation(cx))
            .children(self.plan_panel())
            // Decisions the agent is waiting on stay pinned in view, never scrolled away.
            .children(self.sign_in_choices(cx))
            .children(self.permission_panels(cx))
            .children(self.switch_failure_strip(cx))
            .children(error.map(error_strip))
            .children(self.queued_messages(cx))
            .children(self.command_menu_list(cx))
            .children(self.mention_menu_list(cx))
            .child(self.composer_box(cx))
    }
}

impl AgentView {
    /// The ways to sign in, when the agent is waiting for one to be chosen.
    fn sign_in_choices(&self, cx: &Context<Self>) -> Option<Div> {
        let choices = self.authentication(cx);
        if choices.is_empty() {
            return None;
        }
        let row = theme::row()
            .flex_wrap()
            .gap_2()
            .px_3()
            .pb_2()
            .flex_shrink_0()
            .children(choices);
        Some(row)
    }

    /// What a link in a reply does when opened.
    fn links(&self, cx: &Context<Self>) -> Links {
        let view = cx.weak_entity();
        let open: LinkOpener = std::rc::Rc::new(move |destination, _, cx| {
            let opened = view.update(cx, |view, cx| view.open_link(destination, cx));
            if let Err(error) = opened {
                tracing::warn!(target: "orin::agents", %error, "link opened after the session closed");
            }
        });
        Links {
            open,
            controls: self.controls.clone(),
        }
    }

    /// Show `message` above the message box, for a link pressed in vain.
    fn say(&mut self, message: &str, cx: &mut Context<Self>) {
        self.error = Some(message.to_owned());
        cx.notify();
    }

    /// Web links open in the browser, project files in Code; anything else says it can't.
    pub(crate) fn open_link(&mut self, destination: &str, cx: &mut Context<Self>) {
        match reply_link(&self.root, destination) {
            ReplyLink::External(url) => cx.open_url(&url),
            ReplyLink::File(path) => cx.emit(AgentAction::OpenProjectFile(path)),
            ReplyLink::Outside => self.say(link_outside_project(), cx),
            ReplyLink::Unopenable => self.say(link_unopenable(), cx),
            ReplyLink::Here => {}
        }
    }
}

/// The session's error, above the message box.
fn error_strip(message: String) -> Div {
    let colors = theme::colors();
    let glyph = div()
        .pt(theme::scaled(ICON_OFFSET))
        .child(icon(Icon::Error, colors.error));
    theme::row()
        .flex_shrink_0()
        .items_start()
        .mx_3()
        .mb_2()
        .px_2()
        .py_1()
        .gap_2()
        .rounded(theme::scaled(theme::RADIUS))
        .bg(rgb(colors.error_surface))
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(colors.error))
        .child(glyph)
        .child(div().flex_1().min_w_0().whitespace_normal().child(message))
}

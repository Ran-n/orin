/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:35.305871
+ Revised: 	2026/12/02 16:35:31.450434
*/

//! A chat window's title: "Orin — Chat" until something is said, then "Orin — " and the first
//! message's first 40 characters, on the window and in its title bar. The bar is the main
//! window's in miniature: the logo and "Orin", the chat's title, the drag space and, on Windows,
//! the window buttons.

use super::ChatWindow;
use crate::{
    agent_view::AgentView,
    assets,
    layout::{caption_inset, drag_space, window_controls},
    theme,
};
use gpui::{AnyElement, Context, Entity, Window, div, img, prelude::*, rgb};

/// What a chat is called until something is said in it.
pub const CHAT: &str = "Chat";
/// The most characters of the first message the title shows.
const TITLE_LENGTH: usize = 40;
const LOGO_SIZE: f32 = 20.0;
/// The space at either end of the bar, in logical pixels, as in the main window's.
const TITLE_PADDING: f32 = 8.0;

/// The chat's name: "Chat", then the first 40 characters of the first message, with "…" when it
/// goes on.
pub fn chat_name(first: Option<&str>) -> String {
    let Some(first) = first.map(str::trim).filter(|first| !first.is_empty()) else {
        return CHAT.to_owned();
    };
    let mut name: String = first.chars().take(TITLE_LENGTH).collect();
    if first.chars().nth(TITLE_LENGTH).is_some() {
        name = name.trim_end().to_owned();
        name.push('…');
    }
    name
}

/// The window's title: "Orin — " and the chat's name.
pub fn window_title(first: Option<&str>) -> String {
    format!("Orin — {}", chat_name(first))
}

/// The first message of the conversation, on its first line.
fn first_message(view: &AgentView) -> Option<String> {
    view.snapshot.task_title()
}

impl ChatWindow {
    /// Set the window's title when what it says has changed.
    pub(super) fn sync_title(
        &mut self,
        view: &Entity<AgentView>,
        window: &mut Window,
        cx: &Context<Self>,
    ) {
        let title = window_title(first_message(view.read(cx)).as_deref());
        if title != self.title {
            window.set_window_title(&title);
            self.title = title;
        }
    }

    /// The bar along the top, which moves the window.
    pub(super) fn title_bar(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let controls = window_controls(window);
        let colors = theme::colors();
        theme::row()
            .h(theme::scaled(theme::TITLE_BAR_HEIGHT))
            .flex_shrink_0()
            .pl(theme::scaled(caption_inset() + TITLE_PADDING))
            .when(controls.is_none(), |bar| {
                bar.pr(theme::scaled(TITLE_PADDING))
            })
            .gap_2()
            .bg(rgb(colors.panel))
            .border_b_1()
            .border_color(rgb(colors.border))
            .child(self.logo(window))
            .child(self.name(cx))
            .child(drag_space("chat-title-drag"))
            .children(controls)
            .into_any_element()
    }

    /// The mascot and "Orin", as the main window's bar begins.
    fn logo(&self, window: &Window) -> AnyElement {
        let pixels = (theme::metric(LOGO_SIZE) * window.scale_factor()).round() as u32;
        theme::row()
            .flex_shrink_0()
            .gap_2()
            .child(img(assets::mascot(pixels)).size(theme::scaled(LOGO_SIZE)))
            .child(div().text_color(rgb(theme::colors().text)).child("Orin"))
            .into_any_element()
    }

    /// The chat's name, muted, ending with "…" when the bar is too narrow for it.
    fn name(&self, cx: &Context<Self>) -> AnyElement {
        let first = self.view(cx).and_then(|view| first_message(view.read(cx)));
        theme::ellipsized(chat_name(first.as_deref()))
            .debug_selector(|| "chat-window-name".to_owned())
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(theme::colors().muted))
            .into_any_element()
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:28:14.881191
+ Revised: 	2026/12/27 04:09:32.365465
*/

//! What each region shows in its header and body: the agents, and the status pill the
//! conversation and agents share. The conversation and the terminal have their own parts.

mod conversation;
mod terminal;

use crate::{
    assets::Icon,
    controls::{ControlSpec, Emphasis},
    menus::{Menu, MenuPress},
    regions::RegionParts,
    shared::SharedAccess,
    texts::tabs as texts,
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, div, prelude::*, rgb};
use orin_settings::RegionId;

pub const NEW_AGENT_ID: &str = "new-agent";
/// + New agent in Workbench's Agents view, beside the column's own +.
pub const NEW_AGENT_VIEW_ID: &str = "new-agent-view";
const PILL_DOT: f32 = 7.0;

impl Workspace {
    /// What the region `id` shows, `width` logical pixels wide.
    pub fn region_parts(&self, id: RegionId, width: f32, cx: &Context<Self>) -> RegionParts {
        match id {
            RegionId::Agents if self.has_conversation_region(cx) => {
                self.agents_parts(NEW_AGENT_ID, cx)
            }
            RegionId::Agents => self.agents_column_parts(cx),
            RegionId::Conversation => self.conversation_parts(cx),
            RegionId::Review => self.review_parts(width, cx),
            RegionId::Documents => self.documents_parts(cx),
            RegionId::Terminal => self.terminal_parts(cx),
            RegionId::Sidebar => self.sidebar_parts(cx),
            RegionId::Editor => self.editor_parts(cx),
            RegionId::Tiles => self.tiles_parts(width, cx),
        }
    }

    /// Whether conversations have a region of their own; otherwise the agents region holds them.
    fn has_conversation_region(&self, cx: &Context<Self>) -> bool {
        self.settings(cx)
            .layout
            .arrangement()
            .regions()
            .contains(&RegionId::Conversation)
    }

    /// The agents grouped by what they need, under + New agent (its control id `new_agent`).
    pub(super) fn agents_parts(&self, new_agent: &'static str, cx: &Context<Self>) -> RegionParts {
        let anchor = new_agent;
        let new_agent = ControlSpec::new(new_agent, &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(Emphasis::Ghost)
            .tooltip(texts::start_an_agent())
            .icon_text(Icon::Plus, texts::new_agent(), move |view, window, cx| {
                view.toggle_menu(MenuPress::new(Menu::NewAgent, anchor), window, cx)
            });
        let history = if anchor == NEW_AGENT_VIEW_ID {
            super::history_button::HISTORY_VIEW_ID
        } else {
            super::history_button::HISTORY_ID
        };
        RegionParts {
            header: vec![new_agent, self.history_button(history, cx)],
            body: self.agent_list.clone().into_any_element(),
            panel_ground: true,
        }
    }

    fn status_pill(&self, label: &str, color: u32) -> AnyElement {
        let colors = theme::colors();
        theme::row()
            .flex_shrink_0()
            .gap_1()
            .px_2()
            .rounded_full()
            .border_1()
            .border_color(rgb(colors.border))
            .text_size(theme::scaled(theme::TINY_TEXT))
            .text_color(rgb(colors.soft_text))
            .child(
                div()
                    .size(theme::scaled(PILL_DOT))
                    .rounded_full()
                    .bg(rgb(color)),
            )
            .child(label.to_owned())
            .into_any_element()
    }
}

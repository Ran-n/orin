/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 11:10:00.000000
+ Revised: 	2026/12/27 04:09:32.408658
*/

//! The conversation region: the selected session's name, its status ("Switching…" while it
//! moves to another engine), and Stop while it works.

use crate::{
    agent_view::{status_color, status_label},
    assets::Icon,
    controls::ControlSpec,
    layout::header_title,
    regions::RegionParts,
    shared::SharedAccess,
    texts::regions as texts,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, prelude::*};
use orin_agents::AgentStatus;

impl Workspace {
    /// The selected session's status as a pill, with Stop while it works.
    pub(super) fn conversation_parts(&self, cx: &Context<Self>) -> RegionParts {
        let header = match self.agent_list.read(cx).selected_session(cx) {
            None => vec![header_title(texts::conversation())],
            Some(index) => self.conversation_header(index, cx),
        };
        RegionParts {
            header,
            body: self.conversation.clone().into_any_element(),
            panel_ground: false,
        }
    }

    /// The session's name and status pill, with Stop while its turn runs.
    fn conversation_header(&self, index: usize, cx: &Context<Self>) -> Vec<AnyElement> {
        let list = self.agent_list.read(cx);
        let view = list.agents[index].view.read(cx);
        let (status, busy) = (view.snapshot.status, view.snapshot.is_busy());
        let name = crate::agent_list::session_name(index);
        let pill = match view.switching_to() {
            // Moving to another engine reads as work under way; the message box names the model.
            Some(_) => self.status_pill(texts::switching(), status_color(AgentStatus::Working)),
            None => self.status_pill(status_label(status), status_color(status)),
        };
        let mut header = vec![header_title(&name), pill];
        if busy {
            header.push(self.stop_control(index, cx));
        }
        header
    }

    fn stop_control(&self, index: usize, cx: &Context<Self>) -> AnyElement {
        let view = self.agent_list.read(cx).agents[index].view.clone();
        ControlSpec::new("conversation-stop", &self.controls, cx)
            .single_press()
            .enabled(!self.closing(cx))
            .tooltip(texts::stop_turn())
            .icon_text(Icon::Stop, texts::stop(), move |_, _, cx| {
                view.update(cx, |view, cx| view.cancel(cx))
            })
    }
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 11:10:00.000000
//+ Revised: 	2026/11/25 19:51:10.449947
// -----------------------------------------------------------------------------

//! The conversation region: the selected session's name, its status, and Stop while it works.

use crate::{
    agent_view::{status_color, status_label},
    assets::Icon,
    controls::ControlSpec,
    layout::header_title,
    regions::RegionParts,
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, prelude::*};

impl Workspace {
    /// The selected session's status as a pill, with Stop while it works.
    pub(super) fn conversation_parts(&self, cx: &Context<Self>) -> RegionParts {
        let header = match self.agent_list.read(cx).selected_session(cx) {
            None => vec![header_title("Conversation")],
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
        let snapshot = &list.agents[index].view.read(cx).snapshot;
        let (status, busy) = (snapshot.status, snapshot.is_busy());
        let name = format!(
            "{} {}",
            crate::agent_list::short_label(list.agents[index].provider),
            index + 1
        );
        let mut header = vec![
            header_title(&name),
            self.status_pill(status_label(status), status_color(status)),
        ];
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
            .tooltip("Stop the agent's turn")
            .icon_text(Icon::Stop, "Stop", move |_, _, cx| {
                view.update(cx, |view, cx| view.cancel(cx))
            })
    }
}

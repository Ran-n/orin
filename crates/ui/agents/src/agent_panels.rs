// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 08:39:25.884327
//+ Revised: 	2026/11/24 07:48:38.762497
// -----------------------------------------------------------------------------

//! What stays pinned above an agent's message box: its plan, the approvals and sign-in it is
//! waiting on, and the files it changed.

mod changed_files;
mod choices;
mod permission;

pub use choices::{ChoiceSet, choice_buttons};
pub use permission::RequestScrolls;

use super::{
    agent_details::plan_row,
    agent_view::AgentView,
    controls::{ControlSpec, Emphasis},
    theme,
};
use gpui::{AnyElement, Context, Div, Stateful, div, prelude::*, rgb};
use orin_agents::{AgentStatus, AuthMethod};

const PLAN_ID: &str = "agent-plan";
const PLAN_MAX_HEIGHT: f32 = 140.0;
const PLAN_ROW_GAP: f32 = 2.0;
const PLAN_RADIUS: f32 = 6.0;
/// The status an agent gives a finished plan entry.
const COMPLETED: &str = "completed";

impl AgentView {
    /// The agent's plan as a checklist, pinned above the message box while work remains.
    pub fn plan_panel(&self) -> Option<AnyElement> {
        let plan = &self.snapshot.plan;
        let done = plan
            .iter()
            .filter(|entry| entry.status == COMPLETED)
            .count();
        if plan.is_empty() || (done == plan.len() && !self.snapshot.is_busy()) {
            return None;
        }
        let panel = plan_frame()
            .child(plan_progress(done, plan.len()))
            .children(plan.iter().map(plan_row));
        Some(panel.into_any_element())
    }

    /// One button per way to sign in, the first as the main action; none unless the agent is
    /// waiting for a sign-in.
    pub fn authentication(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        if self.snapshot.status != AgentStatus::AuthRequired {
            return vec![];
        }
        self.snapshot
            .auth_methods
            .iter()
            .enumerate()
            .map(|(index, method)| self.authentication_button(index, method, cx))
            .collect()
    }

    fn authentication_button(
        &self,
        index: usize,
        method: &AuthMethod,
        cx: &Context<Self>,
    ) -> AnyElement {
        let id = method.id.clone();
        let emphasis = if index == 0 {
            Emphasis::Primary
        } else {
            Emphasis::Normal
        };
        ControlSpec::new(format!("authenticate-{id}"), &self.controls, cx)
            .emphasis(emphasis)
            .text(method.name.clone(), move |view, _, cx| {
                view.authenticate(&id, cx)
            })
    }
}

/// The plan's box: a bordered, scrolling checklist pinned above the message box.
fn plan_frame() -> Stateful<Div> {
    let colors = theme::colors();
    theme::column()
        .id(PLAN_ID)
        .flex_shrink_0()
        .max_h(theme::scaled(PLAN_MAX_HEIGHT))
        .overflow_y_scroll()
        .mx_3()
        .mb_2()
        .px_2()
        .py_1()
        .gap(theme::scaled(PLAN_ROW_GAP))
        .rounded(theme::scaled(PLAN_RADIUS))
        .border_1()
        .border_color(rgb(colors.border))
        .bg(rgb(colors.panel))
        .text_size(theme::scaled(theme::SMALL_TEXT))
}

/// "Plan · 2 of 5 done", the line at the top of the plan.
fn plan_progress(done: usize, total: usize) -> Div {
    div()
        .flex_shrink_0()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child(format!("Plan · {done} of {total} done"))
}

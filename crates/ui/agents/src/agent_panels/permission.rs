// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:39.305592
//+ Revised: 	2026/11/29 18:34:14.243215
// -----------------------------------------------------------------------------

//! An approval the agent is waiting on: what it wants to do and the choices it offers.

use super::choices::{ChoiceSet, choice_buttons};
use crate::{
    agent_details::{detail_count, tool_details},
    agent_view::AgentView,
    assets::Icon,
    controls::{icon, reveals_focus},
    theme,
};
use gpui::{AnyElement, Context, Div, ScrollHandle, SharedString, Stateful, div, prelude::*, rgb};
use orin_agents::{PendingPermission, ToolCall};
use std::{cell::RefCell, collections::HashMap};

/// How tall an approval request grows before it scrolls.
const PANEL_MAX_HEIGHT: f32 = 220.0;
const PANEL_RADIUS: f32 = 8.0;
/// The warning icon sits a little lower to line up with the first line of the request.
const ICON_OFFSET: f32 = 2.0;

/// How far each waiting request is scrolled, by its id. Kept while it waits; filled in as it is
/// drawn, hence the cell.
#[derive(Default)]
pub struct RequestScrolls(RefCell<HashMap<String, ScrollHandle>>);

impl RequestScrolls {
    fn of(&self, request_id: &str) -> ScrollHandle {
        let mut scrolls = self.0.borrow_mut();
        scrolls.entry(request_id.to_owned()).or_default().clone()
    }

    /// Forget the requests that are answered.
    fn keep(&self, waiting: &[PendingPermission]) {
        self.0.borrow_mut().retain(|id, _| {
            waiting
                .iter()
                .any(|request| request.request_id.as_str() == id.as_str())
        });
    }
}

impl AgentView {
    pub fn permission_panels(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        self.request_scrolls
            .keep(&self.snapshot.pending_permissions);
        self.snapshot
            .pending_permissions
            .iter()
            .map(|request| self.permission_panel(request, cx))
            .collect()
    }

    /// One approval request: what the agent wants to do, what it touches, and the agent's own
    /// choices.
    fn permission_panel(&self, request: &PendingPermission, cx: &Context<Self>) -> AnyElement {
        let scroll = self.request_scrolls.of(&request.request_id);
        reveals_focus(panel_box(&request.request_id), &scroll)
            .child(request_title(&request.title))
            .children(self.request_details(request))
            .child(self.choices_row(request, cx))
            .into_any_element()
    }

    /// The agent's own choices for the request, in a row that wraps.
    fn choices_row(&self, request: &PendingPermission, cx: &Context<Self>) -> Div {
        theme::row()
            .flex_shrink_0()
            .flex_wrap()
            .gap_2()
            .children(choice_buttons(
                &ChoiceSet {
                    request,
                    prefix: "permission",
                    controls: &self.controls,
                },
                cx,
                |view: &mut Self, request, option, cx| view.permission(request, option, cx),
            ))
    }

    /// What the tool call behind the request touches, boxed, when the agent said.
    fn request_details(&self, request: &PendingPermission) -> Option<Div> {
        let lines = self.request_lines(request);
        (!lines.is_empty()).then(|| details_box(lines))
    }

    /// What the tool call behind the request runs and touches, a line each; none when the agent
    /// didn't say.
    pub(crate) fn request_lines(&self, request: &PendingPermission) -> Vec<String> {
        self.call_behind(request)
            .map(|tool| tool_details(tool, &self.root))
            .unwrap_or_default()
    }

    /// How many lines [`Self::request_lines`] would have if it gave them all.
    pub(crate) fn request_line_count(&self, request: &PendingPermission) -> usize {
        self.call_behind(request)
            .map_or(0, |tool| detail_count(tool, &self.root))
    }

    fn call_behind(&self, request: &PendingPermission) -> Option<&ToolCall> {
        let calls = &self.snapshot.tool_calls;
        calls
            .iter()
            .find(|tool| tool.id == request.tool_call_id)
            .map(|tool| &**tool)
    }
}

/// The request's box, outlined in the warning colour and scrolling past its maximum height.
fn panel_box(request_id: &str) -> Stateful<Div> {
    let colors = theme::colors();
    theme::column()
        .id(SharedString::from(format!("permission-{request_id}")))
        .flex_shrink_0()
        .max_h(theme::scaled(PANEL_MAX_HEIGHT))
        .overflow_y_scroll()
        .mx_3()
        .mb_2()
        .p_2()
        .gap_2()
        .border_1()
        .border_color(rgb(colors.warning))
        .rounded(theme::scaled(PANEL_RADIUS))
        .bg(rgb(colors.panel))
}

/// The lines a tool call touches, one per line, in the code font.
fn details_box(lines: Vec<String>) -> Div {
    let colors = theme::colors();
    theme::column()
        .flex_shrink_0()
        .px_2()
        .py_1()
        .rounded(theme::scaled(theme::RADIUS))
        .bg(rgb(colors.background))
        .font_family(theme::code_font())
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(colors.soft_text))
        .children(
            lines
                .into_iter()
                .map(|line| div().whitespace_normal().child(line)),
        )
}

fn request_title(title: &str) -> Div {
    let glyph = div()
        .pt(theme::scaled(ICON_OFFSET))
        .child(icon(Icon::Error, theme::colors().warning));
    let text = div()
        .flex_1()
        .min_w_0()
        .whitespace_normal()
        .child(title.to_owned());
    theme::row()
        .flex_shrink_0()
        .items_start()
        .gap_2()
        .child(glyph)
        .child(text)
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use crate::{agent_view::AgentView, test_session::session};
    use gpui::{TestAppContext, VisualTestContext};
    use orin_agents::{PendingPermission, PermissionOption};
    use std::{
        path::PathBuf,
        sync::{Arc, Mutex},
    };

    fn request(id: &str) -> PendingPermission {
        PendingPermission {
            request_id: id.into(),
            title: format!("Run {id}"),
            tool_call_id: format!("call-{id}"),
            options: vec![PermissionOption {
                option_id: "allow".into(),
                name: "Allow".into(),
                kind: "allow_once".into(),
            }],
        }
    }

    fn conversation(cx: &mut TestAppContext) -> (gpui::Entity<AgentView>, &mut VisualTestContext) {
        let session = Arc::new(Mutex::new(session()));
        cx.add_window_view(|_, cx| {
            AgentView::new(session, PathBuf::from("project"), Default::default(), cx)
        })
    }

    /// The panels drawn for the waiting requests `ids`.
    fn panels_for(
        view: &gpui::Entity<AgentView>,
        ids: &[&str],
        cx: &mut VisualTestContext,
    ) -> usize {
        view.update(cx, |view, cx| {
            view.snapshot.pending_permissions = ids.iter().map(|id| request(id)).collect();
            view.permission_panels(cx).len()
        })
    }

    #[gpui::test]
    fn regression_each_waiting_request_has_a_panel_and_an_answered_one_goes(
        cx: &mut TestAppContext,
    ) {
        let (view, cx) = conversation(cx);
        assert_eq!(panels_for(&view, &["one", "two"], cx), 2);
        assert_eq!(
            panels_for(&view, &["two"], cx),
            1,
            "the answered request is gone"
        );
        assert_eq!(panels_for(&view, &[], cx), 0);
    }

    #[test]
    fn unit_an_answered_request_drops_its_scroll_position() {
        let scrolls = super::RequestScrolls::default();
        scrolls.of("one");
        scrolls.of("two");
        scrolls.keep(&[request("two")]);
        let kept: Vec<String> = scrolls.0.borrow().keys().cloned().collect();
        assert_eq!(kept, vec!["two".to_owned()]);
    }
}

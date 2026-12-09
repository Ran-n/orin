/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.063928
+ Revised: 	2026/12/02 16:35:21.063928
*/

//! Settings › Agents › Launch, drawn: a block per agent with its variables (Name, Value, ×),
//! Add variable, and Launch through. A name that can't be used and a wrapper that isn't there are
//! outlined in the error colour with why.
//!
//! Doesn't own: the fields and writing them back (`launch_fields.rs`) or the wrapper check
//! (`launch_wrapper.rs`).

use super::super::setting;
use super::launch_fields::{AGENTS, AgentFields, VariableRow, text_of};
use crate::{
    assets::Icon, controls::ControlSpec, editor::TextEditor, settings_page::SettingsPage,
    shared::SharedAccess, theme,
};
use gpui::{AnyElement, Context, Div, Entity, div, prelude::*, px, rgb};
use orin_settings::{MAX_LAUNCH_VARIABLES, name_problem};

const LAUNCH_HELP: &str = "Environment variables each agent starts with, and a program to start it \
                           through, such as a sandbox or direnv exec. Used the next time this \
                           agent starts. Kept in plain text in the settings file and never synced; \
                           keep API keys in the agent's own settings.";
/// What a wrapper that isn't there says.
const NO_SUCH_PROGRAM: &str = "No such program";

/// A field in its box, outlined in the error colour when it has a `problem`.
fn boxed(field: &Entity<TextEditor>, problem: Option<&'static str>) -> Div {
    let colors = theme::colors();
    let height = theme::metric(theme::CODE_LINE) + 2. * theme::metric(theme::CODE_PADDING);
    let border = match problem {
        Some(_) => colors.error,
        None => colors.border,
    };
    div()
        .h(px(height))
        .bg(rgb(colors.background))
        .border_1()
        .border_color(rgb(border))
        .rounded_sm()
        .child(field.clone())
}

/// Why a field is outlined, in the error colour under it.
fn problem_line(problem: &'static str) -> AnyElement {
    div()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().error))
        .child(problem)
        .into_any_element()
}

impl SettingsPage {
    /// The section: what it does, then one block per agent.
    pub(super) fn launch_setting(&self, cx: &Context<Self>) -> AnyElement {
        let blocks = self
            .launch
            .agents
            .iter()
            .enumerate()
            .map(|(index, fields)| self.launch_block(index, fields, cx));
        setting(
            "Launch",
            LAUNCH_HELP,
            theme::column().gap_4().children(blocks).into_any_element(),
        )
    }

    fn launch_block(&self, index: usize, fields: &AgentFields, cx: &Context<Self>) -> AnyElement {
        let rows = fields
            .rows
            .iter()
            .enumerate()
            .map(|(row, variable)| self.variable_row((index, row), variable, cx));
        let full = fields.rows.len() >= MAX_LAUNCH_VARIABLES;
        let add = ControlSpec::new(
            format!("agents-launch-{}-add", fields.id),
            &self.controls,
            cx,
        )
        .enabled(!self.closing(cx) && !full)
        .text("Add variable", move |page, _, cx| {
            page.add_launch_variable(index, cx)
        });
        theme::column()
            .gap_2()
            .child(
                div()
                    .text_color(rgb(theme::colors().text))
                    .child(AGENTS[index].1),
            )
            .children(rows)
            .child(theme::row().child(add))
            .child(self.wrapper_row(fields))
            .into_any_element()
    }

    /// Name, Value and ×, with why a name isn't used under them.
    fn variable_row(
        &self,
        (index, row): (usize, usize),
        variable: &VariableRow,
        cx: &Context<Self>,
    ) -> AnyElement {
        let name = text_of(&variable.name, cx);
        let problem = name_problem(name.trim());
        let id = format!("agents-launch-{}-remove-{row}", AGENTS[index].0);
        let remove = ControlSpec::new(&id, &self.controls, cx)
            .enabled(!self.closing(cx))
            .tooltip("Remove this variable")
            .icon(Icon::Close, move |page, _, cx| {
                page.remove_launch_variable((index, row), cx)
            });
        let fields = theme::row()
            .gap_2()
            .child(boxed(&variable.name, problem).w(px(220.)))
            .child(boxed(&variable.value, None).flex_1().min_w_0())
            .child(remove);
        theme::column()
            .gap_1()
            .child(fields)
            .children(problem.map(problem_line))
            .into_any_element()
    }

    /// Launch through: the wrapper's field, with "No such program" once it was looked for.
    fn wrapper_row(&self, fields: &AgentFields) -> AnyElement {
        let label = div()
            .w(px(120.))
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(theme::colors().muted))
            .child("Launch through");
        let missing = fields.wrapper_missing.then_some(NO_SUCH_PROGRAM);
        theme::column()
            .gap_1()
            .child(
                theme::row()
                    .gap_2()
                    .child(label)
                    .child(boxed(&fields.wrapper, missing).flex_1().min_w_0()),
            )
            .children(missing.map(problem_line))
            .into_any_element()
    }
}

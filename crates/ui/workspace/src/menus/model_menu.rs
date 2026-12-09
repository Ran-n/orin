/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:20:05.443479
+ Revised: 	2026/12/02 16:35:32.785518
*/

//! The model chip's menu: every engine's models, grouped under the name people know them by
//! (Claude, ChatGPT, Gemini). The session's own engine changes model in place; another engine's
//! model starts the session again there before the first message, and after it moves the
//! conversation there; it is greyed while a turn runs.

use super::{
    entry::{Entry, Heading, Item},
    option_menu::choice_item,
};
use crate::{
    agent_list::{EngineModel, EngineModels, ModelChoice, OptionChoice},
    controls::Availability,
    workspace::Workspace,
};
use gpui::{App, Context, Window};
use orin_agents::{ConfigChoice, ConfigOption, Provider};

/// The id of an engine's heading in the model menu.
pub(crate) fn group_id(provider: Provider) -> String {
    format!("agent-model-group-{}", provider.id())
}

/// The id of another engine's model in the model menu.
pub(crate) fn other_model_id(provider: Provider, value: &str) -> String {
    format!("agent-model-{}-{value}", provider.id())
}

/// What the menu needs of a session to list one engine's models.
struct Group<'a> {
    session: usize,
    engine: &'a EngineModels,
    /// Whether the session takes a choice now.
    open: Availability,
}

impl Workspace {
    /// Each engine's heading, then its models, for the session at `session`.
    pub(super) fn model_entries(&self, session: usize, open: Availability, cx: &App) -> Vec<Entry> {
        let engines = self.agent_list.read(cx).engine_models(session, cx);
        engines
            .iter()
            .flat_map(|engine| {
                group_entries(&Group {
                    session,
                    engine,
                    open,
                })
            })
            .collect()
    }
}

fn group_entries(group: &Group) -> Vec<Entry> {
    let mut entries = vec![Entry::Heading(heading(group.engine))];
    if let Some(models) = &group.engine.models {
        entries.extend(
            models
                .choices
                .iter()
                .map(|choice| Entry::Item(model_item(group, models, choice))),
        );
    }
    entries
}

/// The engine's name; greyed, with its status under it and the reason on hover, when its models
/// can't be listed.
fn heading(engine: &EngineModels) -> Heading {
    let why = engine.unavailable.as_ref();
    Heading {
        id: group_id(engine.provider),
        text: engine.provider.models_name().into(),
        availability: Availability::from(why.is_none()),
        note: why.map(|why| why.status.into()),
        tooltip: why.map(|why| why.reason.clone().into()),
    }
}

/// A model with its description beside it; the session's current one ticked.
fn model_item(group: &Group, models: &ConfigOption, choice: &ConfigChoice) -> Item {
    let item = match &group.engine.choice {
        ModelChoice::InSession => choice_item(group.session, models, choice, group.open),
        ModelChoice::Restart | ModelChoice::CarryOver => {
            other_model(group, models, choice).enabled(group.open)
        }
        ModelChoice::Blocked(reason) => other_model(group, models, choice)
            .enabled(Availability::Disabled)
            .tooltip(Some(reason.clone())),
    };
    item.detail(choice.description.clone())
}

/// A model of an engine the session doesn't run on: choosing it moves the session there.
fn other_model(group: &Group, models: &ConfigOption, choice: &ConfigChoice) -> Item {
    let provider = group.engine.provider;
    let session = group.session;
    let (option, value) = (models.id.clone(), choice.value.clone());
    let switch = move |view: &mut Workspace, _: &mut Window, cx: &mut Context<Workspace>| {
        view.agent_list.update(cx, |list, cx| {
            let choice = OptionChoice {
                option: &option,
                value: &value,
            };
            let model = EngineModel {
                engine: provider,
                choice,
            };
            list.switch_engine(session, model, cx)
        })
    };
    Item::new(
        other_model_id(provider, &choice.value),
        choice.name.clone(),
        switch,
    )
    .checked(false)
    .tooltip(choice.description.clone())
}

#[cfg(test)]
mod tests;

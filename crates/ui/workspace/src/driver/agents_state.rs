/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:20:13.114175
+ Revised: 	2026/12/02 16:35:31.543043
*/

//! The agents as the test driver reads them: those on offer and their models, their sign-ins, and each
//! conversation's message box (the draft's text and what the chip says goes with it: the open
//! file, its selected lines, and whether they are too long).

use crate::{
    agent_list::{AgentList, provider_id},
    agent_view::AgentView,
};
use gpui::App;
use serde_json::{Value, json};

/// The agents on offer, whether each one is available, and the models Orin keeps for it.
pub(super) fn providers_state(list: &AgentList) -> Vec<Value> {
    list.providers
        .iter()
        .map(|(provider, status)| {
            let models = list.cached_models(*provider);
            let values = models.map(|models| {
                let choices = models.choices.iter();
                choices.map(|choice| choice.value.as_str()).collect::<Vec<_>>()
            });
            json!({"id": provider_id(*provider), "available": status.available, "cached_models": values})
        })
        .collect()
}

pub(super) fn accounts_state(list: &AgentList) -> Option<Vec<Value>> {
    let accounts = list.accounts.as_ref()?;
    let states = accounts.iter().map(|account| {
        json!({
            "id": provider_id(account.provider),
            "installed": account.cli.is_some(),
            "sign_in": account.sign_in,
        })
    });
    Some(states.collect())
}

pub(super) fn draft_state(view: &AgentView, cx: &App) -> Value {
    let context = view.sent_context(cx);
    json!({
        "text": view.composer.read(cx).buffer().text(),
        "context": context.map(|context| json!({
            "name": context.name,
            "file": context.file,
            "lines": context.selection.as_ref().map(|(lines, _)| lines.label()),
            "too_long": context.too_long(),
        })),
    })
}

/// Where the conversation is in moving to another engine: the model it moves to, or why it
/// couldn't; both `null` while it stays.
pub(super) fn switch_state(view: &AgentView) -> Value {
    json!({
        "to": view.switching_to().map(|target| target.label()),
        "failed": view.switch_failure(),
    })
}

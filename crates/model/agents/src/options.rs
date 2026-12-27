/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/12 10:31:30.046143
+ Revised: 	2026/12/27 04:19:14.886756
*/

//! Session options an agent offers (model, reasoning effort, mode), read from ACP.
//!
//! Current adapters describe them as `configOptions` and change them with
//! `session/set_config_option`; older ones only list `models` and use `session/set_model`.
//! Both are presented the same way.

mod results;

pub use results::{OptionOutcome, OptionResult, OptionTicket};

use crate::{
    limits::{id_fits, label},
    texts::conversation,
};
use orin_i18n::{Language, current};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The most options a session keeps, and the most choices one of them offers.
const MAX_OPTIONS: usize = 32;
const MAX_CHOICES: usize = 500;
/// The category of the option that chooses the model.
pub const MODEL: &str = "model";
/// The category of the option that chooses how long the agent thinks.
const EFFORT: &str = "thought_level";
/// The category of the option that chooses how freely the agent acts (its mode).
pub const MODE: &str = "mode";
/// Option categories shown as pickers, in display order.
pub const SHOWN_CATEGORIES: [&str; 3] = [MODEL, EFFORT, MODE];
/// The modes in which a tool that changes files asks first, as each engine names it: Claude Code's
/// and Gemini CLI's `default`, Codex's `read-only`, and the test fixture's `ask`.
const ASKING_MODES: [&str; 3] = ["default", "read-only", "ask"];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigChoice {
    pub value: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigOption {
    pub id: String,
    pub name: String,
    /// ACP category such as `model`, `thought_level`, or `mode`; `None` for agent-specific options.
    pub category: Option<String>,
    pub current: String,
    pub choices: Vec<ConfigChoice>,
    /// Set through the older `session/set_model` request.
    pub legacy_model: bool,
}

impl ConfigOption {
    pub fn current_name(&self) -> &str {
        self.choices
            .iter()
            .find(|choice| choice.value == self.current)
            .map_or(self.current.as_str(), |choice| choice.name.as_str())
    }

    pub fn offers(&self, value: &str) -> bool {
        self.choices.iter().any(|choice| choice.value == value)
    }

    /// Its name as shown: the agent's own, or Orin's for a model option that came without one. Agents
    /// name theirs in English, so in another language the options Orin knows have Orin's names.
    pub fn shown_name(&self) -> &str {
        if current() == Language::English && !self.legacy_model {
            return &self.name;
        }
        match self.category.as_deref() {
            Some(MODEL) => conversation::model(),
            Some(EFFORT) => conversation::effort(),
            Some(MODE) => conversation::mode(),
            _ => &self.name,
        }
    }

    /// The option that chooses the model.
    pub fn is_model(&self) -> bool {
        self.category.as_deref() == Some(MODEL)
    }

    /// The option that chooses the agent's mode.
    pub fn is_mode(&self) -> bool {
        self.category.as_deref() == Some(MODE)
    }

    /// The mode it offers in which a tool that changes files asks every time; `None` when it
    /// offers none Orin knows.
    pub fn asking_value(&self) -> Option<&'static str> {
        ASKING_MODES.into_iter().find(|mode| self.offers(mode))
    }

    /// Shown as a picker in the session header.
    pub fn shown(&self) -> bool {
        self.category
            .as_deref()
            .is_some_and(|category| SHOWN_CATEGORIES.contains(&category))
    }
}

/// The options in a `session/new` result, which may list models the older way.
pub fn from_session(result: &Value) -> Vec<ConfigOption> {
    let mut options = from_config_options(&result["configOptions"]);
    let has_model = options.iter().any(ConfigOption::is_model);
    if !has_model && let Some(model) = from_models(&result["models"]) {
        options.insert(0, model);
    }
    options
}

/// Select-type entries of a `configOptions` array; other kinds are not shown yet.
pub fn from_config_options(value: &Value) -> Vec<ConfigOption> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter(|option| option["type"].as_str().is_none_or(|kind| kind == "select"))
        .filter_map(config_option)
        .take(MAX_OPTIONS)
        .collect()
}

/// The id or value that `value` names, when it can be kept whole.
fn whole_id(value: &Value) -> Option<&str> {
    value.as_str().filter(|id| id_fits(id))
}

/// One `configOptions` entry; `None` when it has no id, no current value, or no choices.
fn config_option(option: &Value) -> Option<ConfigOption> {
    let id = whole_id(&option["id"]).filter(|id| !id.is_empty())?;
    let mut choices = Vec::new();
    collect_choices(&option["options"], &mut choices);
    let current = whole_id(&option["currentValue"])?.to_owned();
    (!choices.is_empty()).then(|| ConfigOption {
        id: id.to_owned(),
        name: label(option["name"].as_str().unwrap_or(id)),
        category: option["category"].as_str().map(label),
        current,
        choices,
        legacy_model: false,
    })
}

/// Choices may be flat or grouped (`{group, name, options: [...]}`).
fn collect_choices(value: &Value, choices: &mut Vec<ConfigChoice>) {
    for entry in value.as_array().into_iter().flatten() {
        if choices.len() >= MAX_CHOICES {
            return;
        }
        if let Some(value) = entry["value"].as_str() {
            choices.extend(choice(value, entry));
        } else if entry["options"].is_array() {
            collect_choices(&entry["options"], choices);
        }
    }
}

/// The choice of `value`, as `entry` names and describes it; `None` when the value is too long to
/// keep whole, since a cut one would be another choice.
fn choice(value: &str, entry: &Value) -> Option<ConfigChoice> {
    id_fits(value).then(|| ConfigChoice {
        value: value.to_owned(),
        name: label(entry["name"].as_str().unwrap_or(value)),
        description: entry["description"].as_str().map(label),
    })
}

/// The older `models` block: `{currentModelId, availableModels: [{modelId, name}]}`.
fn from_models(value: &Value) -> Option<ConfigOption> {
    let current = whole_id(&value["currentModelId"])?.to_owned();
    let choices = model_choices(value)?;
    (!choices.is_empty()).then(|| ConfigOption {
        id: MODEL.into(),
        name: "Model".into(),
        category: Some(MODEL.into()),
        current,
        choices,
        legacy_model: true,
    })
}

/// The `availableModels` entries that have an id; `None` when the list is missing.
fn model_choices(value: &Value) -> Option<Vec<ConfigChoice>> {
    Some(
        value["availableModels"]
            .as_array()?
            .iter()
            .filter_map(model_choice)
            .take(MAX_CHOICES)
            .collect(),
    )
}

fn model_choice(model: &Value) -> Option<ConfigChoice> {
    choice(model["modelId"].as_str()?, model)
}

/// The request that sets `option` to `value` in `session`.
pub fn set_request(id: u64, session: &str, option: &ConfigOption, value: &str) -> Value {
    if option.legacy_model {
        super::protocol::request(
            id,
            "session/set_model",
            json!({"sessionId": session, "modelId": value}),
        )
    } else {
        super::protocol::request(
            id,
            "session/set_config_option",
            json!({"sessionId": session, "configId": option.id, "value": value}),
        )
    }
}

#[cfg(test)]
mod tests;

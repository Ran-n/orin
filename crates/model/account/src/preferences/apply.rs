//! Applying a document to the settings, each field on its own: a value out of the settings'
//! limits, or one only a newer Orin knows, is refused by name and the rest still applies.

use super::{
    document::System,
    fields::{AGENT_CHAT, AGENT_OPTIONS, KEYMAPS, SYNCED},
};
use orin_settings::WorkspaceSettings;
use serde_json::Value;

/// `current` with each choice `value` names over it: a document from an Orin that knew fewer
/// choices leaves the others as this computer has them. `None` when `value` isn't such an object.
fn overlaid<T>(current: &T, value: &Value) -> Option<T>
where
    T: serde::Serialize + serde::de::DeserializeOwned,
{
    let mut merged = serde_json::to_value(current).ok()?;
    for (choice, chosen) in value.as_object()? {
        // A choice only a newer Orin knows is left out rather than refusing the rest.
        if merged.get(choice).is_some() {
            merged[choice] = chosen.clone();
        }
    }
    read(&merged)
}

/// What applying a document did: the fields changed, and those whose values were refused.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    pub changed: Vec<&'static str>,
    pub refused: Vec<&'static str>,
}

/// Apply `document` to `settings`, each field on its own: a value out of the settings' limits, or
/// one only a newer Orin knows, is refused and logged by name, and the rest still applies.
pub fn apply(document: &Value, settings: &mut WorkspaceSettings, system: System) -> Applied {
    let applied = apply_quietly(document, settings, system);
    for field in &applied.refused {
        tracing::info!(target: "orin::account", field, "A synced preference was not applied");
    }
    applied
}

/// [`apply`], without logging what was refused.
pub fn apply_quietly(
    document: &Value,
    settings: &mut WorkspaceSettings,
    system: System,
) -> Applied {
    let mut applied = Applied::default();
    for field in SYNCED.iter().copied() {
        let value = if field == KEYMAPS {
            &document[KEYMAPS][system.key()]
        } else {
            &document[field]
        };
        if value.is_null() && field != KEYMAPS {
            continue;
        }
        let mut changed = settings.clone();
        let fits = set(field, value, &mut changed).is_some() && changed.validate().is_ok();
        if !fits {
            applied.refused.push(field);
        } else if changed != *settings {
            *settings = changed;
            applied.changed.push(field);
        }
    }
    applied
}

/// Set `field` of `settings` to `value`; `None` when it isn't a value of that field.
fn set(field: &str, value: &Value, settings: &mut WorkspaceSettings) -> Option<()> {
    match field {
        "theme" => settings.appearance.theme = read(value)?,
        "text_size" => settings.appearance.text_size = read(value)?,
        "layout" => settings.layout.kind = read(value)?,
        "markdown_preview" => settings.markdown_preview = read(value)?,
        "selected_provider" => settings.selected_provider = known_agent(value)?,
        AGENT_OPTIONS => settings.agent_options = read(value)?,
        "check_updates" => settings.updates.check_automatically = read(value)?,
        AGENT_CHAT => settings.agent_chat = overlaid(&settings.agent_chat, value)?,
        KEYMAPS => {
            settings.keymap.overrides = read(value).or(value.is_null().then(Default::default))?
        }
        _ => return None,
    }
    Some(())
}

fn read<T: serde::de::DeserializeOwned>(value: &Value) -> Option<T> {
    serde_json::from_value(value.clone()).ok()
}

/// An agent this Orin knows; a newer Orin's is refused rather than read as the default.
fn known_agent(value: &Value) -> Option<String> {
    let id = value.as_str()?;
    orin_settings::AGENT_IDS
        .contains(&id)
        .then(|| id.to_owned())
}

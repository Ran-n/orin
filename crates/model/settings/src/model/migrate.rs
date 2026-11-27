// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:47.997765
//+ Revised: 	2026/11/17 17:28:11.148434
// -----------------------------------------------------------------------------

//! Upgrading settings files written by older versions of Orin, one schema step at a time.

use super::{Layout, ViewerMode};
use crate::SettingsError;
use serde_json::{Map, Value, json};

/// Version 1 had one pane switch (agents or code), a terminal below it, and a numeric viewer mode.
/// Version 2 shows every area side by side, so the switch is dropped and a hidden terminal becomes
/// a collapsed Terminal column.
pub(super) fn migrate_v1(mut value: Value) -> Result<Value, SettingsError> {
    let object = settings_object(&mut value)?;
    let viewer_mode = take_viewer_mode(object)?;
    let terminal_visible = take_terminal_visible(object)?;
    object.remove("active_pane");
    let columns = json!({"terminal": {"collapsed": !terminal_visible}});
    object.insert("viewer_mode".into(), serde_json::to_value(viewer_mode)?);
    object.insert("columns".into(), columns);
    object.insert("schema_version".into(), 2.into());
    tracing::info!(target: "orin::settings", "workspace settings upgraded from schema 1");
    Ok(value)
}

/// Version 3 replaces the four columns with regions. Their widths don't map onto the regions,
/// so every width starts at its default; the review is hidden only if both Files and Code were,
/// and the terminal drawer is open if the Terminal column was.
pub(super) fn migrate_v2(mut value: Value) -> Result<Value, SettingsError> {
    let object = settings_object(&mut value)?;
    let columns = object.remove("columns").unwrap_or(Value::Null);
    let collapsed = |column: &str| -> Result<bool, SettingsError> {
        match columns.get(column).and_then(|state| state.get("collapsed")) {
            None => Ok(false),
            Some(Value::Bool(collapsed)) => Ok(*collapsed),
            Some(_) => Err(SettingsError::Invalid("column state")),
        }
    };
    let mut layout = Layout::default();
    layout.supervisor.pane.review.visible = !(collapsed("files")? && collapsed("code")?);
    layout.terminal_open = !collapsed("terminal")?;
    object.insert("layout".into(), serde_json::to_value(layout)?);
    object.insert("schema_version".into(), 3.into());
    tracing::info!(target: "orin::settings", "workspace settings upgraded from schema 2");
    Ok(value)
}

fn settings_object(value: &mut Value) -> Result<&mut Map<String, Value>, SettingsError> {
    value
        .as_object_mut()
        .ok_or(SettingsError::Invalid("settings must be an object"))
}

/// Version 1 kept the viewer mode as its position in `ViewerMode::ALL`.
fn take_viewer_mode(object: &mut Map<String, Value>) -> Result<ViewerMode, SettingsError> {
    let invalid = SettingsError::Invalid("viewer mode");
    match object.remove("viewer_mode") {
        None => Ok(ViewerMode::File),
        Some(Value::Number(number)) => number
            .as_u64()
            .and_then(|index| ViewerMode::ALL.get(usize::try_from(index).ok()?).copied())
            .ok_or(invalid),
        Some(_) => Err(invalid),
    }
}

fn take_terminal_visible(object: &mut Map<String, Value>) -> Result<bool, SettingsError> {
    match object.remove("terminal_visible") {
        None => Ok(true),
        Some(Value::Bool(visible)) => Ok(visible),
        Some(_) => Err(SettingsError::Invalid("terminal visibility")),
    }
}

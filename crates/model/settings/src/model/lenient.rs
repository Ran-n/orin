// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:51:03.697194
//+ Revised: 	2026/11/25 19:50:55.193114
// -----------------------------------------------------------------------------

//! Reading a choice by its name: a name this version does not know (from a newer Orin) becomes the
//! default and is logged, so one unknown choice never keeps the whole file from opening. A value
//! of the wrong kind is damage, not a newer choice, and is still refused.

use super::pages::Page;
use serde::{
    Deserialize, Deserializer,
    de::{DeserializeOwned, Error},
};
use serde_json::Value;

/// A choice, or its default for an unknown name.
pub(super) fn known<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    let value = Value::deserialize(deserializer)?;
    known_value(value)
        .map(Option::unwrap_or_default)
        .map_err(D::Error::custom)
}

/// A choice that may be absent; an unknown name counts as absent.
pub(super) fn known_or_none<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    match Value::deserialize(deserializer)? {
        Value::Null => Ok(None),
        value => known_value(value).map_err(D::Error::custom),
    }
}

/// The open page; a page this version doesn't know is none, so the regions show.
pub(super) fn known_page<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Page>, D::Error> {
    let value = Value::deserialize(deserializer)?;
    let newer = value.as_object().is_some_and(|object| {
        object.len() == 1 && !object.contains_key("settings") && !object.contains_key("welcome")
    });
    match value {
        Value::Null => Ok(None),
        value if newer => {
            unknown(&value);
            Ok(None)
        }
        value => known_value(value).map_err(D::Error::custom),
    }
}

/// `None` for a name `T` doesn't have; an error for anything that isn't a name.
fn known_value<T: DeserializeOwned>(value: Value) -> Result<Option<T>, serde_json::Error> {
    let name = value.is_string().then(|| value.clone());
    match (serde_json::from_value(value), name) {
        (Ok(choice), _) => Ok(Some(choice)),
        (Err(_), Some(name)) => {
            unknown(&name);
            Ok(None)
        }
        (Err(error), None) => Err(error),
    }
}

pub(super) fn unknown(value: &Value) {
    tracing::warn!(target: "orin::settings", %value, "unknown choice; using the default");
}

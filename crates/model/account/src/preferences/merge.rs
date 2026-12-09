// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:34.265523
//+ Revised: 	2026/11/30 03:59:34.265523
// -----------------------------------------------------------------------------

//! The three-way merge of two computers' preferences against the last document both had: per
//! field, a side that changed it wins over one that didn't; when both did, this computer's does,
//! as it is the one the user just touched. Objects (the agents' options, the shortcuts) merge per
//! entry, so two computers changing different shortcuts keep both.

use serde_json::{Map, Value};

/// `local` and `remote` merged against `base`. A field missing from a side was removed there.
pub fn merge(base: &Value, local: &Value, remote: &Value) -> Value {
    match (base, local, remote) {
        (_, Value::Object(local), Value::Object(remote)) => {
            let empty = Map::new();
            let base = base.as_object().unwrap_or(&empty);
            Value::Object(merge_entries(base, local, remote))
        }
        _ if local == base => remote.clone(),
        _ => local.clone(),
    }
}

fn merge_entries(
    base: &Map<String, Value>,
    local: &Map<String, Value>,
    remote: &Map<String, Value>,
) -> Map<String, Value> {
    let keys = base.keys().chain(local.keys()).chain(remote.keys());
    let mut merged = Map::new();
    for key in keys {
        if merged.contains_key(key) {
            continue;
        }
        let entry = |side: &Map<String, Value>| side.get(key).cloned().unwrap_or(Value::Null);
        let (was, here, there) = (entry(base), entry(local), entry(remote));
        let value = match (&here, &there) {
            (Value::Object(_), Value::Object(_)) => merge(&was, &here, &there),
            _ if here == was => there,
            _ => here,
        };
        if !value.is_null() {
            merged.insert(key.clone(), value);
        }
    }
    merged
}

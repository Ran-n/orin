/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:09:57.165744
+ Revised: 	2026/12/02 16:35:24.289335
*/

//! The model cache's file: kept whole between runs, replaced when unreadable, and only of
//! engines Orin knows.

use super::*;
use crate::ConfigChoice;

fn models(values: &[&str]) -> ConfigOption {
    ConfigOption {
        id: "model".into(),
        name: "Model".into(),
        category: Some("model".into()),
        current: values[0].into(),
        choices: values
            .iter()
            .map(|value| ConfigChoice {
                value: (*value).into(),
                name: value.to_uppercase(),
                description: Some(format!("About {value}")),
            })
            .collect(),
        legacy_model: false,
    }
}

#[test]
fn unit_the_cache_reads_back_what_it_saved() {
    let folder = tempfile::tempdir().unwrap();
    let path = ModelCache::path_beside(&folder.path().join("workspace.json"));
    assert_eq!(path, folder.path().join(MODEL_CACHE_FILE));
    let mut cache = ModelCache::default();
    assert!(cache.record(Provider::Claude, &models(&["opus", "sonnet"])));
    assert!(cache.record(Provider::Gemini, &models(&["pro"])));
    cache.save(&path).unwrap();
    let loaded = ModelCache::load(&path).unwrap();
    assert_eq!(loaded, cache);
    assert_eq!(
        loaded.models(Provider::Claude),
        Some(&models(&["opus", "sonnet"]))
    );
    assert_eq!(loaded.models(Provider::Codex), None);
}

#[test]
fn unit_no_file_yet_is_an_empty_cache() {
    let folder = tempfile::tempdir().unwrap();
    let cache = ModelCache::load(&folder.path().join(MODEL_CACHE_FILE)).unwrap();
    assert_eq!(cache, ModelCache::default());
}

#[test]
fn unit_a_corrupt_file_is_replaced_with_an_empty_cache() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join(MODEL_CACHE_FILE);
    fs::write(&path, b"{not json").unwrap();
    assert_eq!(ModelCache::load(&path).unwrap(), ModelCache::default());
    let replaced: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(replaced, serde_json::json!({"engines": {}}));
}

#[test]
fn unit_an_unknown_engine_and_an_option_not_of_models_are_ignored() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join(MODEL_CACHE_FILE);
    let mut effort = models(&["low"]);
    effort.category = Some("thought_level".into());
    let file = serde_json::json!({"engines": {
        "copilot": {"option": models(&["x"]), "read_at": 1},
        "codex": {"option": models(&["gpt"]), "read_at": 2},
        "gemini": {"option": effort, "read_at": 3},
    }});
    fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();
    let cache = ModelCache::load(&path).unwrap();
    assert_eq!(cache.models(Provider::Codex), Some(&models(&["gpt"])));
    assert_eq!(cache.models(Provider::Gemini), None);
    assert_eq!(cache.engines.len(), 1);
}

#[test]
fn unit_only_a_new_list_changes_the_cache_not_the_model_a_session_chose() {
    let mut cache = ModelCache::default();
    assert!(cache.record(Provider::Codex, &models(&["gpt", "mini"])));
    let mut chosen = models(&["gpt", "mini"]);
    chosen.current = "mini".into();
    assert!(!cache.record(Provider::Codex, &chosen), "same list");
    assert!(cache.record(Provider::Codex, &models(&["gpt", "mini", "nano"])));
}

#[test]
fn unit_an_oversized_file_is_not_read_but_replaced() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join(MODEL_CACHE_FILE);
    fs::write(&path, vec![b' '; MAX_CACHE_BYTES as usize + 1]).unwrap();
    assert_eq!(ModelCache::load(&path).unwrap(), ModelCache::default());
    assert!(fs::metadata(&path).unwrap().len() < 100);
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 03:59:35.327516
+ Revised: 	2026/12/02 16:35:23.366182
*/

//! The preferences' golden files, from the service: fetching an empty account's, a save, a stale
//! save with the document to merge with, a save without its revision, and deleting them; and
//! Orin's own document of schema 1, `preferences-v1.json`, applied and written back the same, and
//! the one from before it carried Settings › Agents, `preferences-v1-before-agents.json`, still read.

use super::replay::{Replay, TOKEN, golden};
use orin_account::{
    AccountError, Code, Secret, Stored,
    client::Saved,
    preferences::{System, apply, compose, from_settings},
};

fn token() -> Secret {
    Secret::new(TOKEN)
}

#[test]
fn contract_fetch_an_empty_accounts_preferences() {
    let file = golden("preferences-show");
    let replay = Replay::of(&file);
    let stored = replay.client().preferences(&token()).unwrap();
    replay.assert_sent(&file);
    assert_eq!(
        stored,
        Stored {
            revision: 0,
            document: None
        }
    );
}

#[test]
fn contract_save_the_preferences_over_their_revision() {
    let file = golden("preferences-save");
    let replay = Replay::of(&file);
    let saved = replay
        .client()
        .save_preferences(&token(), 0, &file["request"]["body"])
        .unwrap();
    replay.assert_sent(&file);
    assert_eq!(saved, Saved::Revision(1));
}

#[test]
fn contract_a_stale_save_brings_back_the_current_document() {
    let file = golden("preferences-save-stale");
    let replay = Replay::of(&file);
    let saved = replay
        .client()
        .save_preferences(&token(), 4, &file["request"]["body"])
        .unwrap();
    replay.assert_sent(&file);
    assert_eq!(
        saved,
        Saved::Stale(Stored {
            revision: 0,
            document: None
        })
    );
}

#[test]
fn contract_a_save_without_its_revision_is_refused_by_name() {
    // Orin always names the revision; the service's answer to one that doesn't still reads.
    let file = golden("preferences-save-unnamed");
    let replay = Replay::of(&file);
    let refused = replay
        .client()
        .save_preferences(&token(), 0, &file["request"]["body"])
        .unwrap_err();
    assert_eq!(refused, AccountError::Service(Code::RevisionRequired));
}

#[test]
fn contract_delete_the_preferences() {
    let file = golden("preferences-delete");
    let replay = Replay::of(&file);
    replay.client().delete_preferences(&token()).unwrap();
    replay.assert_sent(&file);
}

#[test]
fn contract_the_golden_document_applies_whole_and_is_written_back_the_same() {
    let golden = document("preferences-v1");
    let mut settings = orin_settings::WorkspaceSettings::default();
    let applied = apply(&golden, &mut settings, System::Windows);
    assert!(applied.refused.is_empty(), "{applied:?}");
    assert_eq!(applied.changed.len(), 9, "every field applied: {applied:?}");
    let now = from_settings(&settings, System::Windows);
    assert_eq!(compose(Some(&golden), &now, &now), golden);
    assert_eq!(
        compose(None, &now, &now)["keymaps"]["windows"],
        golden["keymaps"]["windows"]
    );
}

/// Orin's own golden document `name`.
fn document(name: &str) -> serde_json::Value {
    let path = format!("{}/tests/golden/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn contract_a_document_from_before_settings_agents_still_applies_and_keeps_them() {
    let older = document("preferences-v1-before-agents");
    let mut settings = orin_settings::WorkspaceSettings::default();
    settings.agent_chat.send_selection = false;
    let applied = apply(&older, &mut settings, System::Windows);
    assert!(applied.refused.is_empty(), "{applied:?}");
    assert_eq!(applied.changed.len(), 8, "{applied:?}");
    assert!(
        !settings.agent_chat.send_selection,
        "this computer's choice stays"
    );
    let now = from_settings(&settings, System::Windows);
    let saved = compose(Some(&older), &now, &now);
    assert_eq!(
        saved["agent_chat"], now["agent_chat"],
        "and goes up with the next save"
    );
    assert_eq!(saved["theme"], older["theme"]);
}

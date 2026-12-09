// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:59.440607
//+ Revised: 	2026/11/29 23:27:59.440607
// -----------------------------------------------------------------------------

//! The service's golden files (`tests/golden/`, copied from the service's `contract/`): the
//! requests the client sends equal theirs, their answers parse into what the client returns, an
//! unknown field in an answer is ignored, and every error code they hold is one this Orin knows.

use super::replay::{CODE, Replay, TOKEN, filled, golden, golden_folder};
use orin_account::{
    AccountError, Code, Secret,
    wire::{Credentials, PasswordChange, Recovery},
};
use serde_json::Value;
use std::fs;

fn token() -> Secret {
    Secret::new(TOKEN)
}

fn text(file: &Value, field: &str) -> String {
    file["request"]["body"][field].as_str().unwrap().to_owned()
}

fn credentials(file: &Value) -> Credentials {
    Credentials {
        username: text(file, "username"),
        password: Secret::new(text(file, "password")),
        device_name: text(file, "device_name"),
    }
}

#[test]
fn contract_register_and_a_taken_name() {
    let file = golden("accounts-create");
    let replay = Replay::of(&file);
    let made = replay.client().register(&credentials(&file)).unwrap();
    replay.assert_sent(&file);
    assert_eq!(made.account.username, "orin_user");
    assert_eq!(made.token.expose(), TOKEN);
    assert_eq!(made.recovery_code.expose(), CODE);
    let file = golden("accounts-create-taken");
    let replay = Replay::of(&file);
    let taken = replay.client().register(&credentials(&file)).unwrap_err();
    replay.assert_sent(&file);
    assert_eq!(taken, AccountError::Service(Code::UsernameTaken));
}

#[test]
fn contract_sign_in_and_a_wrong_password() {
    let file = golden("sessions-create");
    let replay = Replay::of(&file);
    let signed = replay.client().sign_in(&credentials(&file)).unwrap();
    replay.assert_sent(&file);
    assert_eq!(signed.account.username, "ran");
    let file = golden("sessions-create-wrong");
    let replay = Replay::of(&file);
    let wrong = replay.client().sign_in(&credentials(&file)).unwrap_err();
    replay.assert_sent(&file);
    assert_eq!(wrong, AccountError::Service(Code::WrongCredentials));
}

#[test]
fn contract_recover() {
    let file = golden("accounts-recover");
    let replay = Replay::of(&file);
    let recovery = Recovery {
        username: text(&file, "username"),
        recovery_code: Secret::new(CODE),
        new_password: Secret::new(text(&file, "new_password")),
        device_name: text(&file, "device_name"),
    };
    let made = replay.client().recover(&recovery).unwrap();
    replay.assert_sent(&file);
    assert_eq!(made.recovery_code.expose(), CODE);
}

#[test]
fn contract_the_devices_and_signing_out() {
    let file = golden("sessions-list");
    let replay = Replay::of(&file);
    let sessions = replay.client().sessions(&token()).unwrap();
    replay.assert_sent(&file);
    assert_eq!(sessions.len(), 1);
    assert!(sessions[0].current);
    let file = golden("sessions-delete-current");
    let replay = Replay::of(&file);
    replay.client().sign_out(&token()).unwrap();
    replay.assert_sent(&file);
    let file = golden("sessions-delete-others");
    let replay = Replay::of(&file);
    replay.client().sign_out_others(&token()).unwrap();
    replay.assert_sent(&file);
}

#[test]
fn contract_the_account_its_password_and_deleting_it() {
    let file = golden("account-show");
    let replay = Replay::of(&file);
    assert_eq!(replay.client().account(&token()).unwrap().username, "ran");
    replay.assert_sent(&file);
    let file = golden("account-password");
    let replay = Replay::of(&file);
    let change = PasswordChange {
        current_password: Secret::new(text(&file, "current_password")),
        new_password: Secret::new(text(&file, "new_password")),
    };
    replay.client().change_password(&token(), &change).unwrap();
    replay.assert_sent(&file);
    let file = golden("account-delete");
    let replay = Replay::of(&file);
    let password = Secret::new(text(&file, "password"));
    replay.client().delete_account(&token(), &password).unwrap();
    replay.assert_sent(&file);
}

#[test]
fn contract_a_request_without_a_token_is_refused_as_missing_token() {
    let file = golden("account-show-signed-out");
    let replay = Replay::of(&file);
    let error = replay.client().account(&token()).unwrap_err();
    assert_eq!(error, AccountError::Service(Code::MissingToken));
}

#[test]
fn contract_an_unknown_field_in_an_answer_is_ignored() {
    let file = golden("account-show");
    let mut body = filled(&file["response"]["body"]);
    body["something_newer"] = serde_json::json!({"nested": [1, 2]});
    let replay = Replay::answering(&file, body);
    assert_eq!(replay.client().account(&token()).unwrap().username, "ran");
}

#[test]
fn contract_every_error_code_in_the_golden_files_is_known() {
    let mut codes = 0;
    for entry in fs::read_dir(golden_folder()).unwrap() {
        let file: Value =
            serde_json::from_str(&fs::read_to_string(entry.unwrap().path()).unwrap()).unwrap();
        if let Some(code) = file["response"]["body"]["error"]["code"].as_str() {
            assert!(Code::named(code).is_some(), "{code} is not known");
            codes += 1;
        }
    }
    assert!(codes >= 5, "the golden files were read");
}

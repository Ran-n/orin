// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:59.354257
//+ Revised: 	2026/11/29 23:27:59.354257
// -----------------------------------------------------------------------------

//! Every call the app makes, succeeding and failing with each error the service gives it.

use super::{NEW_PASSWORD, PASSWORD, credentials, recovery, service};
use orin_account::{AccountError, Code, Secret, wire::PasswordChange};

fn refused(code: Code) -> AccountError {
    AccountError::Service(code)
}

#[test]
fn integration_register_signs_in_and_gives_a_recovery_code() {
    let (service, client) = service();
    let made = client
        .register(&credentials("Orin_User", PASSWORD))
        .unwrap();
    assert_eq!(made.account.username, "orin_user");
    assert_eq!(made.recovery_code.expose().len(), 39);
    assert_eq!(client.account(&made.token).unwrap().username, "orin_user");
    assert_eq!(service.sessions_of("orin_user"), 1);
}

#[test]
fn integration_register_refuses_a_taken_name_a_bad_name_and_a_weak_password() {
    let (service, client) = service();
    service.add_account("taken", PASSWORD);
    let register = |name: &str, password: &str| client.register(&credentials(name, password));
    assert_eq!(
        register("taken", PASSWORD).unwrap_err(),
        refused(Code::UsernameTaken)
    );
    assert_eq!(
        register("1bad", PASSWORD).unwrap_err(),
        refused(Code::BadUsername)
    );
    assert_eq!(
        register("fresh", "short").unwrap_err(),
        refused(Code::WeakPassword)
    );
}

#[test]
fn integration_sign_in_with_the_right_and_the_wrong_password() {
    let (service, client) = service();
    service.add_account("orin_user", PASSWORD);
    let signed = client.sign_in(&credentials("orin_user", PASSWORD)).unwrap();
    assert_eq!(signed.account.username, "orin_user");
    let wrong = client
        .sign_in(&credentials("orin_user", "not the password"))
        .unwrap_err();
    assert_eq!(wrong, refused(Code::WrongCredentials));
    let unknown = client
        .sign_in(&credentials("nobody", PASSWORD))
        .unwrap_err();
    assert_eq!(unknown, refused(Code::WrongCredentials));
}

#[test]
fn integration_sign_out_ends_the_token() {
    let (_service, client) = service();
    let made = client
        .register(&credentials("orin_user", PASSWORD))
        .unwrap();
    client.sign_out(&made.token).unwrap();
    assert_eq!(
        client.account(&made.token).unwrap_err(),
        refused(Code::InvalidToken)
    );
    assert_eq!(
        client.sign_out(&made.token).unwrap_err(),
        refused(Code::InvalidToken)
    );
}

#[test]
fn integration_the_devices_and_signing_out_the_others() {
    let (service, client) = service();
    let made = client
        .register(&credentials("orin_user", PASSWORD))
        .unwrap();
    let phone = service.add_session("orin_user", "Phone");
    let sessions = client.sessions(&made.token).unwrap();
    assert_eq!(sessions.len(), 2);
    assert!(sessions[0].current && !sessions[1].current);
    client.sign_out_others(&made.token).unwrap();
    assert_eq!(client.sessions(&made.token).unwrap().len(), 1);
    assert!(client.account(&Secret::new(phone)).is_err());
}

#[test]
fn integration_recover_replaces_the_code_and_the_password() {
    let (service, client) = service();
    let code = service.add_account("orin_user", PASSWORD);
    let lowered = code.to_lowercase().replace('-', " ");
    let made = client.recover(&recovery("orin_user", &lowered)).unwrap();
    assert_ne!(made.recovery_code.expose(), code);
    assert!(
        client
            .sign_in(&credentials("orin_user", NEW_PASSWORD))
            .is_ok()
    );
    let reused = client.recover(&recovery("orin_user", &code)).unwrap_err();
    assert_eq!(reused, refused(Code::WrongCredentials));
}

#[test]
fn integration_change_the_password_and_refuse_a_wrong_current_one() {
    let (_service, client) = service();
    let made = client
        .register(&credentials("orin_user", PASSWORD))
        .unwrap();
    let change = |current: &str| PasswordChange {
        current_password: Secret::new(current),
        new_password: Secret::new(NEW_PASSWORD),
    };
    let wrong = client
        .change_password(&made.token, &change("wrong one!"))
        .unwrap_err();
    assert_eq!(wrong, refused(Code::WrongCredentials));
    client
        .change_password(&made.token, &change(PASSWORD))
        .unwrap();
    assert!(
        client
            .sign_in(&credentials("orin_user", NEW_PASSWORD))
            .is_ok()
    );
}

#[test]
fn integration_delete_the_account_with_its_password() {
    let (service, client) = service();
    let made = client
        .register(&credentials("orin_user", PASSWORD))
        .unwrap();
    let wrong = client
        .delete_account(&made.token, &Secret::new("wrong"))
        .unwrap_err();
    assert_eq!(wrong, refused(Code::WrongCredentials));
    client
        .delete_account(&made.token, &Secret::new(PASSWORD))
        .unwrap();
    assert!(!service.has_account("orin_user"));
    assert_eq!(
        client.account(&made.token).unwrap_err(),
        refused(Code::InvalidToken)
    );
}

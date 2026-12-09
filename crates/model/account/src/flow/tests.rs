// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:58.068481
//+ Revised: 	2026/11/30 03:59:37.837172
// -----------------------------------------------------------------------------

//! Every transition of the sign-in's states, the refused ones included, and late answers; what
//! each answer does is in `tests/answers.rs`.

use super::{Call, Flow, Phase};
use crate::{
    secret::Secret,
    wire::{Account, Session},
    worker::{Answer, Keeping, Outcome},
};

pub(super) fn account(username: &str) -> Account {
    Account {
        username: username.into(),
        display_name: None,
        created_at: "2026-11-29T10:00:00Z".into(),
        picture_revision: None,
    }
}

/// Another device's session.
pub(super) fn other(device: &str) -> Session {
    Session {
        device_name: device.into(),
        created_at: String::new(),
        last_used_at: String::new(),
        current: false,
    }
}

/// This computer's session.
pub(super) fn this(device: &str) -> Session {
    Session {
        current: true,
        ..other(device)
    }
}

pub(super) fn kept(answer: Answer) -> Outcome {
    Outcome {
        answer,
        keeping: Some(Keeping::Stored),
    }
}

/// `flow` after `call` answered `answer`.
pub(super) fn after(mut flow: Flow, call: Call, answer: Outcome) -> Flow {
    let generation = flow.start(call).unwrap();
    assert!(flow.answer(generation, answer));
    flow
}

pub(super) fn signed_in() -> Flow {
    after(
        Flow::new(None),
        Call::SignIn,
        kept(Answer::SignedIn(account("orin_user"))),
    )
}

#[test]
fn unit_a_remembered_username_starts_signed_in_before_any_request() {
    let flow = Flow::new(Some("orin_user".into()));
    assert_eq!(flow.phase(), Phase::SignedIn);
    assert_eq!(flow.username(), Some("orin_user"));
    assert_eq!(Flow::new(None).phase(), Phase::SignedOut);
}

#[test]
fn unit_registering_shows_the_code_until_it_is_saved() {
    let code = Secret::new("ABCD-EFGH");
    let answer = Answer::WithCode {
        account: account("orin_user"),
        code: code.clone(),
    };
    let mut flow = after(Flow::new(None), Call::Register, kept(answer));
    assert_eq!(flow.phase(), Phase::RecoveryCode);
    assert_eq!(flow.code(), Some(&code));
    assert!(flow.signed_in());
    assert!(flow.saved_code());
    assert_eq!(flow.phase(), Phase::SignedIn);
    assert_eq!(flow.code(), None);
    assert!(!flow.saved_code(), "only a shown code can be saved");
}

#[test]
fn unit_the_signed_out_card_offers_only_signing_in() {
    let mut flow = Flow::new(None);
    for call in [
        Call::SignOut,
        Call::Sessions,
        Call::DeleteAccount,
        Call::Check,
    ] {
        let refused = flow.start(call).unwrap_err();
        assert_eq!(refused.phase, Phase::SignedOut, "{call:?}");
    }
    for call in [Call::Register, Call::SignIn, Call::Recover] {
        let mut flow = Flow::new(None);
        assert!(flow.start(call).is_ok(), "{call:?}");
    }
    assert!(flow.start(Call::SignIn).is_ok());
}

#[test]
fn unit_nothing_starts_while_a_request_runs_or_the_code_shows() {
    let mut flow = Flow::new(None);
    flow.start(Call::SignIn).unwrap();
    assert!(flow.start(Call::Register).is_err());
    let answer = Answer::WithCode {
        account: account("orin_user"),
        code: Secret::new("code"),
    };
    let mut flow = after(Flow::new(None), Call::Register, kept(answer));
    assert!(flow.start(Call::SignOut).is_err());
}

#[test]
fn unit_the_signed_in_card_offers_the_account_s_requests() {
    for call in [
        Call::SignOut,
        Call::SignOutOthers,
        Call::Sessions,
        Call::ChangePassword,
        Call::DeleteAccount,
        Call::Check,
    ] {
        assert!(signed_in().start(call).is_ok(), "{call:?}");
    }
    assert!(signed_in().start(Call::SignIn).is_err());
}

#[test]
fn unit_cancel_returns_to_where_the_request_started_and_drops_its_answer() {
    let mut flow = Flow::new(None);
    let generation = flow.start(Call::SignIn).unwrap();
    assert!(flow.cancel());
    assert_eq!(flow.phase(), Phase::SignedOut);
    let late = kept(Answer::SignedIn(account("orin_user")));
    assert!(
        !flow.answer(generation, late),
        "a late answer changes nothing"
    );
    assert_eq!(flow.phase(), Phase::SignedOut);
    assert_eq!(flow.username(), None);
    assert!(!flow.cancel(), "nothing runs to cancel");
}

#[test]
fn unit_an_answer_to_an_older_request_is_dropped_while_a_newer_one_runs() {
    let mut flow = Flow::new(None);
    let first = flow.start(Call::SignIn).unwrap();
    flow.cancel();
    let second = flow.start(Call::SignIn).unwrap();
    assert!(!flow.answer(first, kept(Answer::SignedIn(account("first")))));
    assert!(flow.answer(second, kept(Answer::SignedIn(account("second")))));
    assert_eq!(flow.username(), Some("second"));
}

#[test]
fn unit_a_profile_request_s_refused_token_signs_out_and_drops_a_running_request() {
    let mut flow = signed_in();
    let generation = flow.start(Call::Sessions).unwrap();
    flow.signed_out_elsewhere();
    assert_eq!(flow.phase(), Phase::SignedOut);
    assert_eq!(flow.notice(), Some(&super::Notice::SignedOutElsewhere));
    assert!(!flow.answer(generation, kept(Answer::Sessions(vec![]))));
    let mut signed_out = Flow::new(None);
    signed_out.signed_out_elsewhere();
    assert_eq!(signed_out.notice(), None, "nothing to sign out of");
}

mod answers;

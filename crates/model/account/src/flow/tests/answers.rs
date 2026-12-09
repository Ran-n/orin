// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:58.132843
//+ Revised: 	2026/11/29 23:27:58.132843
// -----------------------------------------------------------------------------

//! What each answer does: failures and their sentences, a refused token, an unreachable service,
//! signing out, and the devices list.

use super::{account, after, kept, other, signed_in, this};
use crate::{
    error::{AccountError, Code},
    flow::{Call, Flow, Notice, Phase},
    worker::{Answer, Keeping, Outcome},
};

#[test]
fn unit_a_failure_returns_to_where_it_started_and_says_why() {
    let error = AccountError::Service(Code::WrongCredentials);
    let flow = after(Flow::new(None), Call::SignIn, Answer::Failed(error).into());
    assert_eq!(flow.phase(), Phase::SignedOut);
    assert_eq!(
        flow.notice().unwrap().sentence(),
        "The username or password is wrong."
    );
}

#[test]
fn unit_a_wrong_recovery_code_is_named_as_such() {
    let error = AccountError::Service(Code::WrongCredentials);
    let flow = after(
        Flow::new(None),
        Call::Recover,
        Answer::Failed(error.clone()).into(),
    );
    assert_eq!(
        flow.notice().unwrap().sentence(),
        "The username or recovery code is wrong."
    );
    let flow = after(
        signed_in(),
        Call::DeleteAccount,
        Answer::Failed(error).into(),
    );
    assert_eq!(flow.phase(), Phase::SignedIn);
    assert_eq!(flow.notice().unwrap().sentence(), "The password is wrong.");
}

#[test]
fn unit_a_refused_token_signs_this_computer_out_and_says_so() {
    let error = AccountError::Service(Code::InvalidToken);
    let flow = after(signed_in(), Call::Sessions, Answer::Failed(error).into());
    assert_eq!(flow.phase(), Phase::SignedOut);
    assert_eq!(flow.username(), None);
    assert_eq!(flow.notice(), Some(&Notice::SignedOutElsewhere));
    assert!(flow.notice().unwrap().sentence().contains("signed out"));
}

#[test]
fn unit_an_unreachable_service_at_start_up_keeps_the_sign_in() {
    let flow = Flow::new(Some("orin_user".into()));
    let unreachable = AccountError::Unreachable("the connection failed".into());
    let mut flow = after(
        flow,
        Call::Check,
        Answer::Failed(unreachable.clone()).into(),
    );
    assert_eq!(flow.phase(), Phase::Unreachable);
    assert!(flow.signed_in());
    assert_eq!(flow.remembered(), Some("orin_user"));
    assert!(flow.start(Call::Sessions).is_err());
    let retried = after(
        flow.clone(),
        Call::Check,
        kept(Answer::Checked(account("orin_user"))),
    );
    assert_eq!(retried.phase(), Phase::SignedIn);
    let flow2 = after(flow.clone(), Call::SignOut, Answer::SignedOut.into());
    assert_eq!(flow2.phase(), Phase::SignedOut);
    // Elsewhere than at start-up, an unreachable service only says so.
    let mut flow = after(
        signed_in(),
        Call::Sessions,
        Answer::Failed(unreachable).into(),
    );
    assert_eq!(flow.phase(), Phase::SignedIn);
    assert!(flow.start(Call::Check).is_ok());
}

#[test]
fn unit_signing_out_and_deleting_forget_the_account() {
    for (call, answer) in [
        (Call::SignOut, Answer::SignedOut),
        (Call::DeleteAccount, Answer::Deleted),
    ] {
        let flow = after(signed_in(), call, answer.into());
        assert_eq!(flow.phase(), Phase::SignedOut);
        assert_eq!(flow.username(), None);
        assert_eq!(flow.remembered(), None);
        assert_eq!(flow.notice(), None);
    }
}

#[test]
fn unit_a_missing_saved_sign_in_signs_out_and_says_so() {
    let flow = after(
        Flow::new(Some("orin_user".into())),
        Call::Check,
        Answer::NoToken.into(),
    );
    assert_eq!(flow.phase(), Phase::SignedOut);
    assert_eq!(flow.notice(), Some(&Notice::NotKept));
}

#[test]
fn unit_signing_out_the_others_keeps_only_this_device() {
    let both = Answer::Sessions(vec![this("Laptop"), other("Phone")]);
    let flow = after(signed_in(), Call::Sessions, both.into());
    assert_eq!(flow.sessions().unwrap().len(), 2);
    let flow = after(flow, Call::SignOutOthers, Answer::OthersSignedOut.into());
    let left = flow.sessions().unwrap();
    assert_eq!(left.len(), 1);
    assert!(left[0].current);
    let flow = after(flow, Call::ChangePassword, Answer::PasswordChanged.into());
    assert_eq!(flow.phase(), Phase::SignedIn);
}

#[test]
fn unit_a_sign_in_kept_for_this_run_only_is_not_remembered() {
    let mut flow = Flow::new(None);
    let generation = flow.start(Call::SignIn).unwrap();
    let outcome = Outcome {
        answer: Answer::SignedIn(account("orin_user")),
        keeping: Some(Keeping::ThisRun),
    };
    flow.answer(generation, outcome);
    assert!(flow.signed_in());
    assert_eq!(flow.keeping(), Keeping::ThisRun);
    assert_eq!(flow.remembered(), None);
}

#[test]
fn unit_a_new_request_forgets_the_last_notice() {
    let error = AccountError::Service(Code::WrongCredentials);
    let mut flow = after(Flow::new(None), Call::SignIn, Answer::Failed(error).into());
    assert!(flow.notice().is_some());
    flow.start(Call::SignIn).unwrap();
    assert_eq!(flow.notice(), None);
    assert_eq!(flow.phase(), Phase::Working(Call::SignIn));
    assert_eq!(flow.phase().key(), "working");
}

#[test]
fn unit_a_cancelled_answer_from_the_worker_returns_to_rest() {
    let flow = after(Flow::new(None), Call::SignIn, Answer::Cancelled.into());
    assert_eq!(flow.phase(), Phase::SignedOut);
}

#[test]
fn unit_an_answer_with_nothing_running_is_dropped() {
    let mut flow = Flow::new(None);
    let generation = flow.generation();
    assert!(!flow.answer(generation, Answer::SignedOut.into()));
}

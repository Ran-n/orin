/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:17.769333
+ Revised: 	2026/12/10 00:31:17.769333
*/

//! The sign-in card's states as the tests see them: which requests each state offers, the words
//! each notice says, and what an answer describes. The profile card is in `card_profile.rs`.

use orin_account::{AccountError, Answer, Call, Code, Flow, Notice, Phase, Secret, wire::Account};

fn account(display_name: Option<&str>, revision: Option<u64>) -> Account {
    Account {
        username: "orin_user".into(),
        display_name: display_name.map(str::to_owned),
        created_at: String::new(),
        picture_revision: revision,
    }
}

#[test]
fn unit_each_phase_has_its_name_in_the_test_driver() {
    let names = [
        (Phase::SignedOut, "signed_out"),
        (Phase::Working(Call::Check), "working"),
        (Phase::RecoveryCode, "recovery_code"),
        (Phase::SignedIn, "signed_in"),
        (Phase::Unreachable, "unreachable"),
    ];
    for (phase, name) in names {
        assert_eq!(phase.key(), name);
    }
}

#[test]
fn unit_a_signed_out_card_offers_sign_in_and_nothing_signed_in_only() {
    let signed_out = Flow::new(None);
    assert!(signed_out.offers(Call::Register));
    assert!(signed_out.offers(Call::Recover));
    assert!(!signed_out.offers(Call::Sessions));
    let signed_in = Flow::new(Some("orin_user".into()));
    assert!(signed_in.offers(Call::Sessions));
    assert!(!signed_in.offers(Call::SignIn));
}

#[test]
fn unit_dismissing_a_notice_forgets_what_it_said() {
    let mut flow = Flow::new(Some("orin_user".into()));
    flow.signed_out_elsewhere();
    assert_eq!(flow.notice(), Some(&Notice::SignedOutElsewhere));
    flow.dismiss();
    assert_eq!(flow.notice(), None);
}

#[test]
fn unit_a_wrong_password_notice_names_the_password_or_the_code() {
    let wrong = |call| Notice::Failed {
        call,
        error: AccountError::Service(Code::WrongCredentials),
    };
    assert_eq!(
        wrong(Call::Recover).sentence(),
        "The username or recovery code is wrong."
    );
    assert_eq!(
        wrong(Call::ChangePassword).sentence(),
        "The password is wrong."
    );
    assert_eq!(
        wrong(Call::DeleteAccount).sentence(),
        "The password is wrong."
    );
    assert_eq!(
        wrong(Call::SignIn).sentence(),
        Code::WrongCredentials.sentence()
    );
}

#[test]
fn unit_each_notice_has_its_sentence_and_code() {
    let busy = Notice::Failed {
        call: Call::Sessions,
        error: AccountError::Service(Code::Busy),
    };
    assert_eq!(
        busy.sentence(),
        AccountError::Service(Code::Busy).sentence()
    );
    assert_eq!(busy.code(), Code::Busy.code());
    let elsewhere = Notice::SignedOutElsewhere;
    assert_eq!(elsewhere.sentence(), Code::InvalidToken.sentence());
    assert_eq!(elsewhere.code(), "signed_out_elsewhere");
    let kept = Notice::NotKept;
    assert!(
        kept.sentence()
            .starts_with("This computer's sign-in wasn't kept")
    );
    assert_eq!(kept.code(), "not_kept");
}

#[test]
fn unit_an_answer_describes_an_account_only_when_it_carries_one() {
    let made = account(None, None);
    assert_eq!(Answer::SignedIn(made.clone()).account(), Some(&made));
    assert_eq!(Answer::Checked(made.clone()).account(), Some(&made));
    let with_code = Answer::WithCode {
        account: made.clone(),
        code: Secret::new("code"),
    };
    assert_eq!(with_code.account(), Some(&made));
    assert_eq!(Answer::Sessions(Vec::new()).account(), None);
    assert_eq!(Answer::SignedOut.account(), None);
}

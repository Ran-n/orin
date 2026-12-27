/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:27:57.729994
+ Revised: 	2026/12/27 03:49:33.550112
*/

//! Every code has its sentence, and the waits read in whole units.

use super::{AccountError, Code};
use crate::{ProfileCall, profile::ProfileNotice};
use orin_i18n::{Language, within};

#[test]
fn unit_every_code_round_trips_through_its_spelling() {
    for code in Code::all() {
        assert_eq!(Code::named(code.code()), Some(code), "{code:?}");
    }
    assert_eq!(Code::all().count(), 23);
    assert_eq!(Code::named("something_new"), None);
}

#[test]
fn unit_every_code_has_a_sentence_ending_in_a_full_stop() {
    for code in Code::all() {
        let sentence = AccountError::Service(code).sentence();
        assert!(sentence.ends_with('.'), "{code:?}: {sentence}");
    }
}

#[test]
fn unit_unreachable_says_orin_works_without_it() {
    let error = AccountError::Unreachable("the connection failed".into());
    assert_eq!(
        error.sentence(),
        "Orin's account service can't be reached. Orin works without it."
    );
    assert_eq!(error.code(), "unreachable");
}

#[test]
fn unit_a_rate_limit_says_how_long_to_wait() {
    let wait = |seconds| {
        AccountError::TooManyAttempts {
            retry_after: seconds,
        }
        .sentence()
    };
    assert_eq!(
        wait(None),
        "Too many attempts. Wait a little, then try again."
    );
    assert_eq!(wait(Some(1)), "Too many attempts. Try again in 1 second.");
    assert_eq!(
        wait(Some(59)),
        "Too many attempts. Try again in 59 seconds."
    );
    assert_eq!(wait(Some(60)), "Too many attempts. Try again in 1 minute.");
    assert_eq!(wait(Some(61)), "Too many attempts. Try again in 2 minutes.");
    assert_eq!(
        wait(Some(900)),
        "Too many attempts. Try again in 15 minutes."
    );
}

#[test]
fn unit_only_a_refused_token_signs_this_computer_out() {
    assert!(AccountError::Service(Code::InvalidToken).signed_out());
    assert!(AccountError::Service(Code::MissingToken).signed_out());
    assert!(!AccountError::Service(Code::WrongCredentials).signed_out());
    assert!(!AccountError::Unreachable(String::new()).signed_out());
}

#[test]
fn unit_the_answers_of_orin_s_own_mistakes_read_as_one() {
    let unreadable = AccountError::Unreadable.sentence();
    let unexpected = AccountError::Unexpected {
        status: 418,
        code: "teapot".into(),
    }
    .sentence();
    assert_eq!(unreadable, unexpected);
    assert_eq!(
        AccountError::Service(Code::NotFound).sentence(),
        AccountError::Service(Code::BadRequest).sentence()
    );
}

#[test]
fn unit_a_kept_notice_follows_the_language() {
    let notice = ProfileNotice::Failed {
        call: ProfileCall::Rename,
        error: AccountError::TooManyAttempts {
            retry_after: Some(61),
        },
    };
    assert_eq!(
        notice.sentence(),
        "The display name wasn't saved. Too many attempts. Try again in 2 minutes."
    );
    within(Language::Galician, || {
        assert_eq!(
            notice.sentence(),
            "Non se gardou o nome visible. Demasiados intentos. Téntao de novo dentro de 2 minutos."
        );
    });
}

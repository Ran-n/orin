// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 02:14:24.463634
//+ Revised: 	2026/11/26 10:09:44.779061
// -----------------------------------------------------------------------------

//! Colours worked out on the highlight thread: plain text until they arrive, the newest text's
//! colours win over a late answer for older text, and old colours are clipped to an edited line.

use crate::{
    editor::{highlight::Highlight, paint::code_runs},
    highlight,
};
use orin_syntax::Token;
use std::{
    path::Path,
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

/// Ask until the colours for `revision` are drawn.
fn settle(highlight: &mut Highlight, revision: u64, text: &str) -> Vec<Vec<Token>> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let tokens = highlight.tokens(revision, usize::MAX, || Arc::from(text));
        if !tokens.is_empty() && tokens.len() == text.split('\n').count() {
            return tokens
                .iter()
                .map(|line| line.iter().map(|(_, token)| *token).collect())
                .collect();
        }
        assert!(Instant::now() < deadline, "the colours never arrived");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn unit_a_file_draws_plain_until_its_colours_arrive() {
    let mut highlight = Highlight::for_path(Path::new("main.rs")).unwrap();
    assert_eq!(highlight.language(), "Rust");
    let first = highlight.tokens(1, usize::MAX, || Arc::from("fn main() {}"));
    assert!(first.is_empty(), "nothing is coloured on the UI thread");
    let tokens = settle(&mut highlight, 1, "fn main() {}");
    assert!(tokens[0].contains(&Token::Keyword));
}

#[test]
fn unit_the_newest_text_wins_and_unchanged_text_is_not_asked_again() {
    let mut highlight = Highlight::for_path(Path::new("main.rs")).unwrap();
    settle(&mut highlight, 1, "// old");
    let mut asked = false;
    highlight.tokens(1, usize::MAX, || {
        asked = true;
        Arc::from("// old")
    });
    assert!(!asked, "an unchanged file is not copied or coloured again");
    let tokens = settle(&mut highlight, 2, "let x = 1;\n// new");
    assert!(tokens[1].contains(&Token::Comment));
    assert!(
        !tokens[0].contains(&Token::Comment),
        "revision 1's colours are gone"
    );
}

/// Wait until the window, taking each new colour, has them all.
fn wait_until_settled() {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        highlight::take_ready();
        if highlight::settled() {
            return;
        }
        assert!(Instant::now() < deadline, "the colours never settled");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn unit_colours_settle_once_every_job_ran_and_a_panicking_job_counts_as_run() {
    let (finish, finished) = mpsc::channel::<()>();
    assert!(highlight::run(move || finished.recv().unwrap()));
    assert!(!highlight::settled(), "a job is still running");
    finish.send(()).unwrap();
    wait_until_settled();
    assert!(highlight::run(|| panic!("a job that fails")));
    wait_until_settled();
}

#[test]
fn unit_old_colours_are_clipped_to_an_edited_line() {
    let font = gpui::font("Consolas");
    // The line got shorter: one token now ends inside the two-byte "é", one lies past the end.
    let tokens = [
        (0..2, Token::Keyword),
        (3..4, Token::Function),
        (6..9, Token::String),
    ];
    let runs = code_runs("fn é", &tokens, &font);
    let lengths: Vec<usize> = runs.iter().map(|run| run.len).collect();
    assert_eq!(
        lengths,
        [2, 3],
        "the keyword keeps its colour; the rest is plain"
    );
}

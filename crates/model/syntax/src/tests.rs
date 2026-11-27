// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:45.012616
//+ Revised: 	2026/11/26 15:30:43.704908
// -----------------------------------------------------------------------------

//! Which tokens real source is highlighted as, and what an edit highlights again.

use super::*;
use std::{process::Command, time::Duration};

fn tokens_of(highlighter: &mut Highlighter, source: &str) -> Vec<Vec<(String, Token)>> {
    let lines: Vec<&str> = source.split('\n').collect();
    highlighter
        .highlight(&lines, usize::MAX)
        .iter()
        .zip(&lines)
        .map(|(tokens, line)| {
            tokens
                .iter()
                .map(|(range, token)| (line[range.clone()].to_owned(), *token))
                .collect()
        })
        .collect()
}

#[test]
fn unit_rust_keywords_strings_comments_and_functions_are_told_apart() {
    let mut rust = Highlighter::for_path(Path::new("src/main.rs")).unwrap();
    assert_eq!(rust.language(), "Rust");
    let lines = tokens_of(
        &mut rust,
        "// note\nfn main() {\n    println!(\"hi\", 42);\n}",
    );
    assert!(lines[0].contains(&("// note".into(), Token::Comment)));
    assert!(lines[1].contains(&("fn".into(), Token::Keyword)));
    assert!(lines[1].contains(&("main".into(), Token::Function)));
    assert!(
        lines[2]
            .iter()
            .any(|(text, token)| text.contains("hi") && *token == Token::String)
    );
    assert!(lines[2].contains(&("42".into(), Token::Number)));
}

#[test]
fn unit_languages_come_from_extensions_names_and_fence_words() {
    for (path, language) in [
        ("a.py", "Python"),
        ("b.js", "JavaScript"),
        ("c.json", "JSON"),
        ("Makefile", "Makefile"),
    ] {
        assert_eq!(
            Highlighter::for_path(Path::new(path)).unwrap().language(),
            language,
            "{path}"
        );
    }
    assert!(Highlighter::for_path(Path::new("notes.txt")).is_none());
    assert!(Highlighter::for_path(Path::new("unknown.zzz")).is_none());
    assert_eq!(
        Highlighter::for_language("rust ignore").unwrap().language(),
        "Rust"
    );
    assert_eq!(
        Highlighter::for_language("py").unwrap().language(),
        "Python"
    );
    assert!(Highlighter::for_language("").is_none());
}

#[test]
fn unit_incremental_highlighting_matches_a_fresh_pass_after_edits() {
    let before = "/* open\nstill comment */\nlet x = \"s\";\nfn f() {}";
    let after = "let y = 1;\nstill comment */\nlet x = \"s\";\nfn f() {}";
    let mut incremental = Highlighter::for_path(Path::new("x.rs")).unwrap();
    tokens_of(&mut incremental, before);
    let edited = tokens_of(&mut incremental, after);
    let fresh = tokens_of(
        &mut Highlighter::for_path(Path::new("x.rs")).unwrap(),
        after,
    );
    assert_eq!(edited, fresh);
    // The block comment no longer opens, so the second line is no longer a comment.
    let original = tokens_of(
        &mut Highlighter::for_path(Path::new("x.rs")).unwrap(),
        before,
    );
    assert!(
        original[1]
            .iter()
            .any(|(_, token)| *token == Token::Comment)
    );
    assert!(!edited[1].iter().any(|(_, token)| *token == Token::Comment));
}

#[test]
fn unit_only_lines_up_to_the_last_shown_are_highlighted() {
    let mut rust = Highlighter::for_path(Path::new("x.rs")).unwrap();
    let lines = ["fn a() {}", "fn b() {}", "fn c() {}"];
    assert_eq!(rust.highlight(&lines, 0).len(), 1);
    assert_eq!(rust.lines.len(), 1);
    assert_eq!(rust.highlight(&lines, 9).len(), 3);
}

#[test]
fn unit_very_long_lines_stay_plain() {
    let mut rust = Highlighter::for_path(Path::new("x.rs")).unwrap();
    let long = "let x = 1; ".repeat(MAX_LINE / 8);
    assert!(rust.highlight(&[long.as_str()], 0)[0].is_empty());
}

/// The window hands a highlighter to its background thread, so it must be `Send`.
#[test]
fn unit_a_highlighter_can_move_to_another_thread() {
    fn send<T: Send>() {}
    send::<Highlighter>();
}

/// Says which languages the child run of [`child_times_a_first_parse`] warms.
const WARMED: &str = "ORIN_SYNTAX_TEST_WARMED";
/// What that run prints before the microseconds it took.
const TOOK: &str = "first parse took ";

/// Run by [`first_parse`] in a process of its own, where no other test compiles grammars.
#[test]
fn child_times_a_first_parse() {
    let Ok(warmed) = std::env::var(WARMED) else {
        return;
    };
    warm(&[warmed.as_str()]);
    let started = std::time::Instant::now();
    Highlighter::for_language("rb")
        .unwrap()
        .highlight(&["first = 1"], 0);
    println!("{TOOK}{}", started.elapsed().as_micros());
}

/// How long the first line of Ruby takes at best in a new process that warmed `warmed`: a busy
/// computer delays some runs, not all of them.
fn fastest_first_parse(warmed: &str) -> Duration {
    let runs = (0..5).map(|_| first_parse(warmed));
    runs.min().expect("a run")
}

/// How long the first line of Ruby takes in a new process that warmed `warmed`.
fn first_parse(warmed: &str) -> Duration {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tests::child_times_a_first_parse", "--nocapture"])
        .env(WARMED, warmed)
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    let (_, took) = text.split_once(TOOK).expect("the child's time");
    let digits = took.lines().next().unwrap();
    Duration::from_micros(digits.trim().parse().unwrap())
}

#[test]
fn unit_warming_skips_unknown_languages_and_makes_the_first_parse_cheaper() {
    // Both time the same grammar: two different ones, beside other tests, could come out either way.
    let cold = fastest_first_parse("no-such-language");
    let warmed = fastest_first_parse("rb");
    assert!(warmed < cold, "{warmed:?} after warming, {cold:?} cold");
}

#[test]
fn regression_an_edit_to_the_line_the_grammar_failed_on_brings_the_colours_back() {
    // A failure was kept for the life of the file, so every later line stayed plain even after the
    // text that caused it was gone.
    let mut rust = Highlighter::for_path(Path::new("src/main.rs")).unwrap();
    tokens_of(&mut rust, "fn a() {}\nfn b() {}\nfn c() {}");
    // As a failure on the second line leaves it.
    rust.failed = true;
    rust.failed_at = Some(1);
    let lines = tokens_of(&mut rust, "fn a() {}\nfn b2() {}\nfn c() {}");
    assert!(
        lines[2].contains(&("fn".into(), Token::Keyword)),
        "{:?}",
        lines[2]
    );
}

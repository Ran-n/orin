/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 16:24:46.581450
+ Revised: 	2026/12/09 23:14:54.530537
*/

//! One run against a real Claude Code session, opt-in with `ORIN_LIVE_AGENT=claude`: Orin's agent
//! on the user's own Claude Code sign-in, in the fixture project. A picture goes with a message,
//! the adapter's commands are listed and `/compact` runs, a file mentioned with `@` is read, the
//! context meter's usage arrives, and a closed session reopens with its messages. It never runs
//! in a normal `--ignored` run, and each answer is printed for the record.

use super::{has, session};
use crate::rendered::{driver::AppDriver, driver::Wait, fixture::LaunchOptions};
use anyhow::{Context, Result, bail, ensure};
use image::{Rgb, RgbImage};
use serde_json::Value;
use std::{path::PathBuf, time::Duration};

const LIVE_ENV: &str = "ORIN_LIVE_AGENT";
/// A real model answers in seconds, but a busy computer and a cold `npx` start take longer.
const ANSWER_WITHIN: Duration = Duration::from_secs(240);

pub fn a_live_claude_code_session_takes_every_feature() -> Result<()> {
    if std::env::var(LIVE_ENV).as_deref() != Ok("claude") {
        eprintln!("SKIPPED: set {LIVE_ENV}=claude to use your Claude Code sign-in");
        return Ok(());
    }
    let mut app = AppDriver::start_with(LaunchOptions {
        open_project: true,
        extra_path: vec![node_folder()?],
        ..LaunchOptions::default()
    })?;
    app.go_live();
    let fixture = app.fixture_file("README.md");
    let transcripts = fixture.parent().map(transcript_folder).transpose()?;
    let result = every_feature(&mut app).and_then(|()| app.shutdown());
    drop(app);
    // Claude Code keeps each folder's conversations in your profile; this scratch folder is
    // gone, so its transcript goes too.
    if let Some(folder) = transcripts.filter(|folder| folder.is_dir()) {
        std::fs::remove_dir_all(&folder).with_context(|| {
            format!(
                "remove Claude Code's transcript of the test at {}",
                folder.display()
            )
        })?;
    }
    result
}

fn every_feature(app: &mut AppDriver) -> Result<()> {
    app.resize(1280, 800)?;
    app.workspace().wait_loaded()?;
    on_claude(app)?;
    picture_described(app)?;
    mention_read(app)?;
    commands_listed_and_compact_runs(app)?;
    usage_reported(app)?;
    reopened_with_its_messages(app)
}

/// Where Claude Code keeps the conversations it had in `folder`: `~/.claude/projects/`, under
/// the folder's path with every character but a letter or digit made a dash.
fn transcript_folder(folder: &std::path::Path) -> Result<PathBuf> {
    let home = std::env::var_os("USERPROFILE").context("USERPROFILE is set")?;
    Ok(PathBuf::from(home)
        .join(".claude")
        .join("projects")
        .join(transcript_name(folder)))
}

fn transcript_name(folder: &std::path::Path) -> String {
    let dash_unless_alphanumeric = |character: char| {
        if character.is_ascii_alphanumeric() {
            character
        } else {
            '-'
        }
    };
    folder
        .to_string_lossy()
        .chars()
        .map(dash_unless_alphanumeric)
        .collect()
}

#[test]
fn unit_a_folders_transcripts_are_named_as_claude_code_names_them() {
    let folder = std::path::Path::new(r"C:\Users\Public\orin-tests\.tmp3BzBcN\fixture");
    assert_eq!(
        transcript_name(folder),
        "C--Users-Public-orin-tests--tmp3BzBcN-fixture"
    );
}

/// The folder on this computer's search path that holds Node.js's `npx`, which fetches the
/// adapter, and the `claude` command Orin asks whether you're signed in.
fn node_folder() -> Result<PathBuf> {
    let path = std::env::var_os("PATH").context("PATH is set")?;
    std::env::split_paths(&path)
        .find(|folder| folder.join("npx.cmd").is_file() && folder.join("claude.cmd").is_file())
        .context("Node.js and Claude Code are on the search path")
}

fn waited() -> Wait {
    Wait {
        within: ANSWER_WITHIN,
        ..Wait::default()
    }
}

/// How many messages the first session holds.
fn messages(state: &Value) -> usize {
    session(state)
        .and_then(|agent| agent["messages"].as_array().map(Vec::len))
        .unwrap_or_default()
}

/// Whether the first session is ready again with at least `turns` exchanges.
fn answered(state: &Value, turns: usize) -> bool {
    session(state).is_some_and(|agent| agent["status"] == "Ready")
        && messages(state) >= turns * 2
        && has(state, "agent-send")
}

/// The last message of the first session, as text.
fn last_reply(state: &Value) -> String {
    session(state)
        .and_then(|agent| agent["messages"].as_array()?.last().cloned())
        .map(|message| message.to_string())
        .unwrap_or_default()
}

/// Start Orin's agent and, unless it chose Claude Code itself, move it to Claude's first model.
fn on_claude(app: &mut AppDriver) -> Result<()> {
    // Greyed for the second the sign-ins take to check.
    app.wait_for_with("the launch button", waited(), |state| {
        super::enabled(state, "start-orin") == Some(true)
    })?;
    app.click("start-orin")?;
    let state = app.wait_for_with("the first session ready", waited(), |state| {
        session(state).is_some_and(|agent| agent["status"] == "Ready") && has(state, "agent-send")
    })?;
    let agent = session(&state).context("a session")?;
    eprintln!("LIVE engine: {}", agent["provider"]);
    if agent["provider"] == "claude" {
        return Ok(());
    }
    app.click("agent-option-chip-model")?;
    // Claude Code's models come from a probe of its adapter, which npx may still be fetching.
    let state = app.wait_for_with("a Claude model in the menu", waited(), |state| {
        first_claude_model(state).is_some()
    })?;
    let claude = first_claude_model(&state).context("a Claude model in the menu")?;
    app.click(&claude)?;
    app.wait_for_with("the session on Claude Code", waited(), |state| {
        session(state)
            .is_some_and(|agent| agent["provider"] == "claude" && agent["status"] == "Ready")
    })?;
    Ok(())
}

fn first_claude_model(state: &Value) -> Option<String> {
    state["controls"].as_array()?.iter().find_map(|control| {
        let id = control["id"].as_str()?;
        id.starts_with("agent-model-claude-").then(|| id.to_owned())
    })
}

/// Type `text` and send it, then wait for turn `turns` to end; the reply, as text.
fn ask(app: &mut AppDriver, text: &str, turns: usize) -> Result<String> {
    app.click("agent-prompt")?;
    app.window.type_text(text)?;
    send_typed(app, turns)
}

/// Send what the message box holds once Send has taken it, and wait for turn `turns` to end.
fn send_typed(app: &mut AppDriver, turns: usize) -> Result<String> {
    app.wait_for("the typed message", |state| {
        super::enabled(state, "agent-send") == Some(true)
    })?;
    app.click("agent-send")?;
    let state = app.wait_for_with("the answer", waited(), |state| answered(state, turns))?;
    Ok(last_reply(&state))
}

/// A picture of a red square on white goes with a message, and the answer names its colour.
fn picture_described(app: &mut AppDriver) -> Result<()> {
    let image = RgbImage::from_fn(240, 160, |x, y| {
        let inside = (70..170).contains(&x) && (30..130).contains(&y);
        if inside {
            Rgb([220, 30, 30])
        } else {
            Rgb([255, 255, 255])
        }
    });
    let path = app.fixture_file("../live-picture.png");
    image.save(&path)?;
    app.attach(&[path])?;
    app.wait_for("the thumbnail", |state| has(state, "attached-remove-0"))?;
    let reply = ask(
        app,
        "What colour is the square in the attached picture? Answer in one word.",
        1,
    )?;
    eprintln!("LIVE picture answer: {reply}");
    ensure!(
        reply.to_lowercase().contains("red"),
        "the picture's colour was named"
    );
    Ok(())
}

/// `@README.md` picked from the menu: the answer quotes the file's first heading, "Fixture".
fn mention_read(app: &mut AppDriver) -> Result<()> {
    app.click("agent-prompt")?;
    app.window.type_text("Quote the first heading of @READ")?;
    app.wait_for("README.md in the menu", |state| {
        has(state, "agent-mention-0")
    })?;
    app.window.enter()?;
    app.window
        .type_text(" exactly, without the # sign, and nothing else.")?;
    let reply = send_typed(app, 2)?;
    eprintln!("LIVE mention answer: {reply}");
    ensure!(reply.contains("Fixture"), "the mentioned file was read");
    Ok(())
}

/// `/` lists the adapter's commands; `/compact` is among them and runs.
fn commands_listed_and_compact_runs(app: &mut AppDriver) -> Result<()> {
    let state = app.state()?;
    let agent = session(&state).context("a session")?;
    let commands: Vec<String> = agent["commands"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|command| command["name"].as_str().map(str::to_owned))
        .collect();
    eprintln!("LIVE commands: {commands:?}");
    ensure!(
        commands.iter().any(|name| name == "compact"),
        "the adapter lists /compact"
    );
    app.click("agent-prompt")?;
    app.window.type_text("/compact")?;
    // The menu's entries keep their place in the full list, so the match isn't `agent-command-0`.
    app.wait_for("the menu on /compact", |state| has(state, "agent-commands"))?;
    let before = messages(&app.state()?);
    app.window.enter()?;
    app.window.enter()?;
    app.wait_for("/compact sent", |state| messages(state) > before)?;
    let state = app.wait_for_with("the compaction", waited(), |state| answered(state, 0))?;
    eprintln!("LIVE compact answer: {}", last_reply(&state));
    Ok(())
}

/// The adapter reports how full the context is, which the meter shows past half.
fn usage_reported(app: &mut AppDriver) -> Result<()> {
    let state = app.state()?;
    let agent = session(&state).context("a session")?;
    eprintln!(
        "LIVE usage: {}; meter drawn: {}",
        agent["usage"],
        has(&state, "context-meter")
    );
    if agent["usage"].is_null() {
        bail!("the adapter sent no usage_update, so the meter can't show");
    }
    Ok(())
}

/// Closed and reopened with Ctrl+Shift+T, the session shows the conversation it had.
fn reopened_with_its_messages(app: &mut AppDriver) -> Result<()> {
    app.click("close-agent-0")?;
    app.wait_for("no session left", |state| {
        state["agent_sessions"]
            .as_array()
            .is_some_and(Vec::is_empty)
    })?;
    app.press("ctrl-shift-t")?;
    let state = app.wait_for_with("the session back with its messages", waited(), |state| {
        session(state).is_some_and(|agent| {
            agent["status"] == "Ready" && agent["messages"].to_string().contains("Fixture")
        })
    })?;
    eprintln!("LIVE reopened with {} messages", messages(&state));
    Ok(())
}

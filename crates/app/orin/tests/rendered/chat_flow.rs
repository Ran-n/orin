/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:37.904952
+ Revised: 	2026/12/02 21:41:24.069295
*/

//! Chats in windows of their own: New chat (Ctrl+Shift+N) beside a project's agent, the chat's
//! window empty and mid-conversation, asking before a working chat ends, its row under "Chats" in
//! the main window, the window's size remembered for the next chat, and a quit that ends every
//! chat and leaves no engine running and no chat folder behind. The agent is the offline fixture.

use super::{
    agent_flow::{current, session},
    assertions::assert_screen,
    driver::{AppDriver, processes},
    fixture::{CHATS, LaunchOptions},
    pages::chat::{ChatWindow, chat_session, chat_windows, drawn},
    pixels, snapshots,
    state::has_control,
};
use anyhow::{Context, Result, ensure};
use std::{
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

/// The fixture's program, as `tasklist` names it.
const FIXTURE_IMAGE: &str = "orin-test-agent.exe";
const QUESTION: &str = "How do I parse JSON in Rust?";
/// A chat window's size the first time, in logical pixels (the tests run at 100 %).
const FIRST_SIZE: (u32, u32) = (720, 800);

/// The fixture agent, on Welcome without a project.
fn with_fixture() -> LaunchOptions {
    LaunchOptions {
        agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
        ..LaunchOptions::default()
    }
}

/// In the dark and the light theme: a chat beside the project's agent, captured empty, then
/// mid-conversation, then asking before it ends; its row in the main window; and a quit with two
/// chats open.
pub fn a_chat_opens_in_its_own_window() -> Result<()> {
    for theme in ["dark", "light"] {
        let before = processes(FIXTURE_IMAGE)?;
        let mut app = AppDriver::start_with(LaunchOptions {
            open_project: true,
            ..with_fixture()
        })?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        app.click("start-orin")?;
        app.wait_for("the project's agent", |state| {
            session(state).is_some_and(|agent| agent["status"] == "Ready")
        })?;
        let chat = app.open_chat()?;
        let size = chat.window.dimensions()?;
        ensure!(
            size == FIRST_SIZE,
            "a first chat window is 720 × 800, not {size:?}"
        );
        capture_chat(&mut app, &chat, &format!("chat-window-empty-{theme}"))?;
        a_message_is_asked_about(&mut app, &chat, theme)?;
        listed_under_chats(&mut app, theme)?;
        asks_before_ending(&mut app, &chat, theme)?;
        app.open_chat()?;
        quit_leaves_nothing(app, &before)?;
    }
    Ok(())
}

/// The first message names the window, and the file change it brings asks first: a chat always
/// asks, so its mode is the engine's asking one and no mode chip is offered.
fn a_message_is_asked_about(app: &mut AppDriver, chat: &ChatWindow, theme: &str) -> Result<()> {
    chat.send(app, QUESTION)?;
    let title = format!("Orin — {QUESTION}");
    let state = app.wait_for("the chat asking before it changes a file", |state| {
        chat.find(state).is_some_and(|entry| {
            entry["title"] == title.as_str()
                && chat_session(state, entry)
                    .is_some_and(|agent| agent["status"] == "WaitingPermission")
        })
    })?;
    let entry = chat.find(&state).context("the chat window")?;
    let agent = chat_session(&state, entry).context("the chat's session")?;
    ensure!(
        current(agent, "mode").as_deref() == Some("ask"),
        "a chat asks: {agent}"
    );
    ensure!(
        drawn(entry, "agent-option-chip-model") && !drawn(entry, "agent-option-chip-mode"),
        "a chat offers its model but no mode: {entry}"
    );
    capture_chat(app, chat, &format!("chat-window-conversation-{theme}"))
}

/// The main window lists the chat after the project's agent, under "Chats", and keeps showing
/// the project's agent.
fn listed_under_chats(app: &mut AppDriver, theme: &str) -> Result<()> {
    let state = app.wait_for("the chat's row", |state| {
        has_control(state, "agent-session-1")
    })?;
    ensure!(
        state["active_agent"] != 1,
        "the chat is never the main window's selected agent"
    );
    assert_screen(app, &state, &format!("agent-list-chats-{theme}"))
}

/// Closing the window while the chat works asks first; Keep chatting keeps it.
fn asks_before_ending(app: &mut AppDriver, chat: &ChatWindow, theme: &str) -> Result<()> {
    chat.window.close();
    app.wait_for("the question before the chat ends", |state| {
        chat.find(state)
            .is_some_and(|entry| drawn(entry, "chat-end"))
    })?;
    capture_chat(
        app,
        chat,
        &format!("chat-window-asks-before-ending-{theme}"),
    )?;
    chat.click(app, "chat-keep")?;
    app.wait_for("the chat kept", |state| {
        chat.find(state)
            .is_some_and(|entry| !drawn(entry, "chat-end"))
    })?;
    Ok(())
}

/// Quit with the project's agent and two chats: every engine ends and no chat folder is left.
fn quit_leaves_nothing(mut app: AppDriver, before: &[u32]) -> Result<()> {
    let chats = app.scratch().join(CHATS);
    ensure!(chat_windows(&app.state()?).len() == 2, "two chats are open");
    app.shutdown()?;
    let left: Vec<u32> = processes(FIXTURE_IMAGE)?
        .into_iter()
        .filter(|id| !before.contains(id))
        .collect();
    ensure!(left.is_empty(), "chat engines were left running: {left:?}");
    ensure!(
        empty(&chats)?,
        "chat folders were left in {}",
        chats.display()
    );
    Ok(())
}

/// From Welcome, without a project: `--chat` opens a chat at once; its window, given another
/// size, is how the next one opens; closing an idle chat's window ends it without asking and
/// deletes its folder.
pub fn a_chat_window_ends_its_chat_and_the_next_opens_as_it_was_left() -> Result<()> {
    let options = LaunchOptions {
        chat_at_start: true,
        ..with_fixture()
    };
    let mut app = AppDriver::start_with(options)?;
    let first = app.chat_opened(0)?;
    ensure!(
        app.state()?["page"] == "welcome",
        "the chat needs no project"
    );
    first.window.resize_outer(900, 700)?;
    let resized = first.window.dimensions()?;
    app.wait_for_saved("the chat window's size", |saved| {
        saved["chat_window"]["width"]
            .as_f64()
            .is_some_and(|width| width > 720.)
    })?;
    let (entry, _) = first.state(&mut app)?;
    let folder = PathBuf::from(entry["folder"].as_str().context("the chat's folder")?);
    ensure!(folder.is_dir(), "a chat works in a folder of its own");
    first.window.close();
    app.wait_for("the idle chat ended", |state| {
        chat_windows(state).is_empty()
    })?;
    ensure!(gone_soon(&folder), "an ended chat's folder is deleted");
    let next = app.open_chat()?;
    let size = next.window.dimensions()?;
    ensure!(
        size == resized,
        "the next chat window opens as the last was left: {size:?}, not {resized:?}"
    );
    app.shutdown()
}

/// The chat window as it is now matches the reviewed screenshot `name`: really drawn, every
/// control on screen whole and apart.
fn capture_chat(app: &mut AppDriver, chat: &ChatWindow, name: &str) -> Result<()> {
    app.wait_for("the code's colours", |state| {
        state["colours_settled"] == true
    })?;
    let capture = chat.window.capture_settled()?;
    let (entry, _) = chat.state(app)?;
    // An empty chat is mostly background by design, under its greeting.
    pixels::assert_drawn_rows(&capture, pixels::SPARSE_ROWS)?;
    pixels::assert_visible_controls(&capture, &entry)?;
    snapshots::assert_snapshot(name, &capture)
}

/// Whether `folder` is deleted within a few seconds. The window leaves at once, and a worker
/// deletes the folder once the chat's engine has stopped.
fn gone_soon(folder: &Path) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while folder.exists() {
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(Duration::from_millis(50));
    }
    true
}

/// Whether `folder` holds nothing, or is gone.
fn empty(folder: &Path) -> Result<bool> {
    match std::fs::read_dir(folder) {
        Ok(mut entries) => Ok(entries.next().is_none()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error.into()),
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:23:07.094401
+ Revised: 	2026/12/02 16:35:22.296240
*/

//! Orin, the one agent: + New agent offers Orin alone, and its model chip lists every signed-in
//! engine's models under Claude, ChatGPT and Gemini, including an engine with no session yet,
//! read by the probe at launch. A first start uses Codex, the default engine; choosing Claude's
//! model before the first message moves the session to that engine. In the dark and the light
//! theme, at 1280 and 1000 px.

use super::{capture, has, session};
use crate::rendered::{driver::AppDriver, fixture::LaunchOptions};
use anyhow::{Result, ensure};
use serde_json::Value;
use std::path::PathBuf;

/// Claude's second model in the model menu of a session on another engine.
pub(crate) const CLAUDE_DEEP: &str = "agent-model-claude-fixture-deep";

/// The fixture speaks for Claude Code and Codex; Gemini CLI isn't installed.
pub(crate) fn two_engines() -> LaunchOptions {
    LaunchOptions {
        open_project: true,
        agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
        env: vec![("ORIN_TEST_ENGINES".to_owned(), "claude,codex".to_owned())],
        ..LaunchOptions::default()
    }
}

/// The values of the models Orin keeps for `engine`.
fn cached(state: &Value, engine: &str) -> Vec<String> {
    let engines = state["agents"].as_array().into_iter().flatten();
    let found = engines.filter(|agent| agent["id"] == engine);
    let models = found.flat_map(|agent| {
        agent["cached_models"]
            .as_array()
            .cloned()
            .unwrap_or_default()
    });
    models
        .filter_map(|model| model.as_str().map(str::to_owned))
        .collect()
}

/// Wait for the probes at launch to have read both engines' models.
pub(crate) fn models_read(app: &mut AppDriver) -> Result<Value> {
    app.wait_for("both engines' models read at launch", |state| {
        !cached(state, "claude").is_empty() && !cached(state, "codex").is_empty()
    })
}

pub fn orin_and_its_grouped_models() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = AppDriver::start_with(two_engines())?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        let state = models_read(&mut app)?;
        ensure!(
            cached(&state, "codex") == ["gpt-fixture", "gpt-fixture-mini"],
            "Codex's own models were read"
        );
        start_orin(&mut app, theme)?;
        model_menu(&mut app, theme)?;
        move_to_claude(&mut app, theme)?;
        app.shutdown()?;
    }
    Ok(())
}

/// + New agent offers Orin, then Set up agents; at both widths.
fn start_orin(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.click("start-orin")?;
    app.wait_for("the first session", |state| {
        session(state).is_some_and(|agent| agent["status"] == "Ready")
    })?;
    for width in [1280, 1000] {
        app.resize(width, 800)?;
        app.click("new-agent")?;
        let state = app.wait_for("the menu", |state| has(state, "new-agent-orin"))?;
        ensure!(
            ["claude", "codex", "gemini"]
                .iter()
                .all(|engine| !has(&state, &format!("new-agent-{engine}"))),
            "an entry per engine is gone"
        );
        capture(app, &state, &format!("new-agent-orin-{theme}-{width}"))?;
        app.press("escape")?;
        app.wait_for("the menu closed", |state| !has(state, "new-agent-orin"))?;
    }
    Ok(())
}

/// The model chip lists ChatGPT's models from the session, Claude's from the cache, Gemini
/// greyed; at both widths.
fn model_menu(app: &mut AppDriver, theme: &str) -> Result<()> {
    for width in [1280, 1000] {
        app.resize(width, 800)?;
        app.click("agent-option-chip-model")?;
        let state = app.wait_for("the grouped model menu", |state| {
            has(state, "agent-option-model-gpt-fixture-mini")
                && has(state, "agent-model-claude-fixture-deep")
        })?;
        for group in ["claude", "codex", "gemini"] {
            let id = format!("agent-model-group-{group}");
            ensure!(has(&state, &id), "{id} is missing");
        }
        ensure!(
            crate::rendered::state::control_enabled(&state, "agent-model-group-gemini")
                == Some(false),
            "Gemini isn't installed, so its heading is greyed"
        );
        capture(
            app,
            &state,
            &format!("agent-models-grouped-{theme}-{width}"),
        )?;
        app.press("escape")?;
        app.wait_for("the menu closed", |state| {
            !has(state, "agent-model-group-claude")
        })?;
    }
    Ok(())
}

/// Before anything is said, Claude's model starts the session again on Claude Code with that
/// model; the row says "Fixture Deep" beside the title, and the engine and model are remembered.
fn move_to_claude(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.resize(1280, 800)?;
    app.click("agent-option-chip-model")?;
    app.wait_for("the model menu", |state| has(state, CLAUDE_DEEP))?;
    app.click(CLAUDE_DEEP)?;
    let state = app.wait_for("the session on Claude Code with its model", |state| {
        state["agent_sessions"]
            .as_array()
            .is_some_and(|sessions| sessions.len() == 1)
            && session(state).is_some_and(|agent| {
                agent["provider"] == "claude"
                    && super::picker::current(agent, "model").as_deref() == Some("fixture-deep")
            })
    })?;
    capture(app, &state, &format!("agent-orin-on-claude-{theme}-1280"))?;
    app.wait_for_saved("the engine and model remembered", |saved| {
        saved["selected_provider"] == "claude"
            && saved["agent_options"]["claude"]["model"] == "fixture-deep"
    })?;
    Ok(())
}

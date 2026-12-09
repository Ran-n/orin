/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:19.800114
+ Revised: 	2026/12/02 16:35:19.800114
*/

//! Resolve with agent: two files merged with conflicts in the fixture project put the button above
//! Changes; a click starts the agent (none was open) and sends it the conflicted files; in the
//! dark and the light theme.

use super::{capture, has, session};
use crate::rendered::{driver::AppDriver, fixture::LaunchOptions, privacy};
use anyhow::{Result, ensure};
use serde_json::json;
use std::{fs, path::Path, path::PathBuf, process::Command};

const BUTTON: &str = "changes-resolve-conflicts";

/// Run Git in `project` with a throwaway identity; `merge` may fail, as a conflict does.
fn git(project: &Path, args: &[&str]) -> Result<bool> {
    let status = Command::new("git")
        .current_dir(project)
        .args([
            "-c",
            "user.name=Orin test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args(["-c", "core.autocrlf=false"])
        .args(args)
        .output()?
        .status;
    Ok(status.success())
}

/// README.md and src/main.rs changed on two branches, then merged: both are in conflict.
fn merge_with_conflicts(project: &Path) -> Result<()> {
    let files = [project.join("README.md"), project.join("src/main.rs")];
    ensure!(git(project, &["commit", "-qam", "base"])?, "base commit");
    ensure!(git(project, &["checkout", "-qb", "other"])?, "branch");
    write_all(&files, "other side\n")?;
    ensure!(git(project, &["commit", "-qam", "other"])?, "other commit");
    ensure!(git(project, &["checkout", "-q", "main"])?, "back to main");
    write_all(&files, "main side\n")?;
    ensure!(git(project, &["commit", "-qam", "main"])?, "main commit");
    ensure!(
        !git(project, &["merge", "-q", "other"])?,
        "the merge has conflicts"
    );
    Ok(())
}

fn write_all(files: &[PathBuf], text: &str) -> Result<()> {
    for file in files {
        fs::write(file, text)?;
    }
    Ok(())
}

pub fn conflicts_are_sent_to_a_new_agent() -> Result<()> {
    for theme in ["dark", "light"] {
        let scratch = privacy::scratch()?;
        let settings = json!({"schema_version": 3, "appearance": {"theme": theme}});
        fs::write(scratch.path().join("settings.json"), settings.to_string())?;
        let options = LaunchOptions {
            open_project: true,
            agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
            ..LaunchOptions::default()
        };
        let mut app = AppDriver::start_in(scratch, options)?;
        app.resize(1280, 800)?;
        app.workspace().wait_loaded()?;
        let project = app
            .fixture_file("README.md")
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        merge_with_conflicts(&project)?;
        app.press("ctrl-shift-g")?;
        let state = app.wait_for("Resolve with agent", |state| has(state, BUTTON))?;
        capture(&mut app, &state, &format!("changes-conflicts-{theme}-1280"))?;
        app.click(BUTTON)?;
        app.wait_for("the conflicts sent to a new agent", |state| {
            session(state).is_some_and(|agent| {
                let messages = agent["messages"].to_string();
                messages.contains("Resolve the merge conflicts")
                    && messages.contains("@README.md")
                    && messages.contains("@src/main.rs")
            })
        })?;
        app.shutdown()?;
    }
    Ok(())
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:19.945843
+ Revised: 	2026/12/02 16:35:19.945843
*/

//! Saving before sending: a word typed into README.md and not saved is on disk once a message
//! goes to the agent, as Settings › Agents › Save open files before sending does by default.

use super::{prompt, session, start_the_agent};
use crate::rendered::driver::AppDriver;
use anyhow::{Result, ensure};
use std::fs;

const TYPED: &str = "unsavedword";

pub fn an_unsaved_file_is_saved_before_a_message_goes() -> Result<()> {
    let mut app = AppDriver::start_with_agent()?;
    app.resize(1280, 800)?;
    start_the_agent(&mut app)?;
    app.explorer().open("README.md")?;
    app.click("editor-input")?;
    app.window.type_text(TYPED)?;
    app.wait_for("the typed word", |state| {
        state["editor_text"]
            .as_str()
            .is_some_and(|text| text.contains(TYPED))
    })?;
    let readme = app.fixture_file("README.md");
    ensure!(
        !fs::read_to_string(&readme)?.contains(TYPED),
        "saved too early"
    );
    prompt(&mut app, "Report your progress.")?;
    app.wait_for("the message sent", |state| {
        session(state).is_some_and(|agent| {
            agent["messages"]
                .to_string()
                .contains("Report your progress.")
        })
    })?;
    // The message goes only once the save is on disk: by now the file holds the word.
    ensure!(
        fs::read_to_string(&readme)?.contains(TYPED),
        "README.md wasn't saved before the message went"
    );
    app.shutdown()
}

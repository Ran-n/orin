/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 04:27:14.011977
+ Revised: 	2026/12/02 16:35:23.848319
*/

//! The fixture's edit calls: each numbered, so every turn's edit is a call of its own, and a turn
//! that makes two small changes to one file without asking, as an agent allowed to edit does.

use super::{Fixture, behavior::message_chunk, update};
use serde_json::{Value, json};
use std::fs;

/// The lines "edit twice" adds to the end of the file, one change each.
pub const FIRST_LINE: &str = "// first change\n";
pub const SECOND_LINE: &str = "// second change\n";

impl Fixture {
    /// The id of the next edit call, counted from `edit-1`.
    pub(super) fn next_edit(&mut self) -> String {
        self.edits += 1;
        self.edit_id()
    }

    /// The id of the edit call made last.
    pub(super) fn edit_id(&self) -> String {
        format!("edit-{}", self.edits)
    }

    /// Two edits to the end of the file, written and reported done, then a closing line.
    pub(super) fn edit_twice(&mut self) -> anyhow::Result<()> {
        for line in [FIRST_LINE, SECOND_LINE] {
            let call = self.append(line)?;
            update(call)?;
        }
        update(message_chunk("Made two changes to src/main.rs."))?;
        self.complete("end_turn")
    }

    /// Add `line` to the end of the file and report it as a finished edit: only the new line, as
    /// a real agent reports a small change.
    fn append(&mut self, line: &str) -> anyhow::Result<Value> {
        let path = self.main_path();
        let mut text = fs::read_to_string(&path)?;
        text.push_str(line);
        fs::write(&path, text)?;
        let id = self.next_edit();
        Ok(
            json!({"sessionUpdate":"tool_call","toolCallId":id,"title":"Update src/main.rs",
            "kind":"edit","status":"completed","locations":[{"path":path}],
            "content":[{"type":"diff","path":path,"oldText":"","newText":line}]}),
        )
    }
}

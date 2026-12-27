/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 14:53:55.454730
+ Revised: 	2026/12/27 04:09:31.766992
*/

//! The review's Changes tab as the test driver reads it: the open review tab, the listed files
//! with their counts, the chosen one, its diff, and the reason when one couldn't be read.

use super::agents_state::english;
use super::state::slashed;
use crate::sentence::Sentence;
use crate::workspace::Workspace;
use gpui::App;
use orin_project::LineChange;
use serde_json::{Value, json};

fn change_state(change: Option<LineChange>) -> Value {
    match change {
        Some(LineChange::Lines { added, removed }) => json!({"added": added, "removed": removed}),
        Some(LineChange::Binary) => json!("binary"),
        Some(LineChange::Uncounted) => json!("uncounted"),
        None => Value::Null,
    }
}

impl Workspace {
    pub(super) fn changes_state(&self, cx: &App) -> Value {
        let changes = self.changes.read(cx);
        let files: Vec<Value> = changes
            .files
            .iter()
            .map(|file| json!({"path": slashed(&file.path), "change": change_state(file.change), "accepted": changes.is_accepted(file)}))
            .collect();
        json!({
            "open_review_tab": self.open_review_tab(cx).key(),
            "changes": {
                "count": changes.count(cx),
                "files": files,
                "chosen": changes.chosen_file().map(|file| slashed(&file.path)),
                "diff_text": changes.diff_text,
                "error": english(|| changes.error.map(Sentence::text)),
                "decision": english(|| changes.decision_note()),
            }
        })
    }
}

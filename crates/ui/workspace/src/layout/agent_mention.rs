/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:12:08.162133
+ Revised: 	2026/12/27 04:12:08.162133
*/

//! Mentioning a file in the selected agent's message: Alt+K (Option+K on macOS) in a document puts
//! `@src/app.rs#5-10 ` (or `@src/app.rs ` without a selection) at the caret of the message box, and
//! **Mention in agent message** on a file's right-click menu does the same without lines. Both
//! reveal the conversation, as Ctrl+1 does, and move the keyboard there.

use super::super::MentionInAgent;
use crate::{shared::SharedAccess, texts::menus as texts, workspace::Workspace};
use gpui::{App, Context, Div, Window, prelude::*};
use orin_agents::mentions::Lines;
use std::path::Path;

/// What a mention of `path` (relative to the project) names: its path with forward slashes, and
/// `#5-10` for the lines given.
pub fn mention_of(path: &Path, lines: Option<(usize, usize)>) -> String {
    let suffix = lines
        .and_then(|(first, last)| Lines::new(first, last))
        .map(Lines::suffix)
        .unwrap_or_default();
    format!("{}{suffix}", path.to_string_lossy().replace('\\', "/"))
}

impl Workspace {
    pub(super) fn mention_keys(root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|view, _: &MentionInAgent, window, cx| {
            view.mention_open_document(window, cx)
        }))
    }

    /// Alt+K: only while the open document's editor has the keyboard; elsewhere the key goes on.
    fn mention_open_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let editor = self.active_code(cx).read(cx).editor.clone();
        let typing_here = editor.is_some_and(|editor| editor.read(cx).focus.is_focused(window));
        let document = self.open_document(cx).filter(|_| typing_here);
        let Some(document) = document else {
            return cx.propagate();
        };
        let mention = mention_of(&document.path, document.lines);
        self.mention_in_agent(&mention, window, cx);
    }

    /// Whether a message box is there to take a mention.
    pub(crate) fn can_mention(&self, cx: &App) -> bool {
        self.agent_list.read(cx).selected_session(cx).is_some() && !self.closing(cx)
    }

    /// Put `@mention ` in the selected agent's message box, revealing its conversation; without
    /// a session, say that one must be started first.
    pub(crate) fn mention_in_agent(
        &mut self,
        mention: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_mention(cx) {
            self.fail(texts::start_an_agent_first(), cx);
            return;
        }
        self.leave_page(window, cx);
        self.reveal_conversation(window, cx);
        self.agent_list
            .update(cx, |list, cx| list.mention_in_selected(mention, window, cx));
        tracing::debug!(target: "orin::desktop", "file mentioned in the agent's message");
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_a_mention_names_the_path_and_its_lines() {
        let path = Path::new("src").join("app.rs");
        assert_eq!(mention_of(&path, Some((5, 10))), "src/app.rs#5-10");
        assert_eq!(mention_of(&path, Some((5, 5))), "src/app.rs#5");
        assert_eq!(mention_of(&path, None), "src/app.rs");
    }
}

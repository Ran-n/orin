/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.532682
+ Revised: 	2026/12/27 04:11:52.936544
*/

//! Asking an agent to resolve merge conflicts: the message names each conflicted file as an
//! @-mention, so it goes with a link, and goes to the selected session through its queue (so it
//! waits while the agent works). With no session open, one of the agent chosen last starts and
//! gets the message once it is there.
//!
//! Doesn't own: which files are in conflict (`orin-project` Git status) or the buttons and menu
//! entry that ask (`orin-ui-workspace` `conflict_resolve.rs`, `orin-ui-project` Changes).

use super::AgentList;
use crate::shared::SharedAccess;
use gpui::Context;
use orin_agents::Provider;
use orin_i18n::{Language, within};
use std::path::Path;

/// The message asking to resolve the conflicts in `paths` (relative to the project), in English as
/// all Orin says to an agent. The files come last, separated by spaces, since a mention runs to the
/// next space: a comma or full stop after one would become part of its path.
pub fn conflicts_message(paths: &[&Path]) -> String {
    let mentions: Vec<String> = paths
        .iter()
        .map(|path| format!("@{}", path.to_string_lossy().replace('\\', "/")))
        .collect();
    let which = if mentions.len() == 1 {
        "this file"
    } else {
        "these files"
    };
    format!(
        "Resolve the merge conflicts in {which}, keeping the intent of both sides; where it isn't \
         clear which is right, ask me before choosing: {}",
        mentions.join(" ")
    )
}

impl AgentList {
    /// Send `message` to the selected session, queued behind what it is doing; with none open,
    /// start the engine + New agent would (the one chosen last, while it is ready) and give it
    /// the message once the session is there.
    pub fn send_to_agent(&mut self, message: String, cx: &mut Context<Self>) {
        if let Some(index) = self.selected_session(cx) {
            self.agents[index]
                .view
                .update(cx, |view, cx| view.queue_message(message, cx));
            tracing::info!(target: "orin::agents", "message sent to the selected agent");
            return;
        }
        let Some(provider) = self.orin_engine(cx) else {
            self.fail(crate::texts::launch::no_engine(), cx);
            return;
        };
        if let Some(reason) = self.launch_block(provider, cx) {
            let logged = within(Language::English, || self.launch_block(provider, cx));
            tracing::warn!(target: "orin::agents", reason = logged, "no agent could start for a message");
            self.fail(reason, cx);
            return;
        }
        self.held_message = Some((provider, message));
        tracing::info!(target: "orin::agents", provider = provider.label(), "agent started for a message");
        self.launch(provider, cx);
    }

    /// A session of `provider` was added at `index`: it takes the message held for one.
    pub(super) fn give_held_message(
        &mut self,
        provider: Provider,
        index: usize,
        cx: &mut Context<Self>,
    ) {
        let held = self.held_message.take_if(|(wanted, _)| *wanted == provider);
        if let (Some((_, message)), Some(tab)) = (held, self.agents.get(index)) {
            tab.view
                .update(cx, |view, cx| view.queue_message(message, cx));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::conflicts_message;
    use std::path::Path;

    #[test]
    fn unit_one_file_is_named_alone() {
        assert_eq!(
            conflicts_message(&[Path::new("src/a.rs")]),
            "Resolve the merge conflicts in this file, keeping the intent of both sides; where it \
             isn't clear which is right, ask me before choosing: @src/a.rs"
        );
    }

    #[test]
    fn unit_two_and_three_files_are_each_a_mention() {
        let two = conflicts_message(&[Path::new("src/a.rs"), Path::new("src/b.rs")]);
        assert!(two.contains("these files"), "{two}");
        assert_eq!(
            orin_agents::mentions::mentioned(&two),
            ["src/a.rs", "src/b.rs"]
        );
        let three = conflicts_message(&[Path::new("a"), Path::new("b"), Path::new("c")]);
        assert_eq!(orin_agents::mentions::mentioned(&three), ["a", "b", "c"]);
    }

    #[test]
    fn unit_windows_separators_become_slashes() {
        let path = Path::new("src").join("a.rs");
        assert!(conflicts_message(&[&path]).ends_with("@src/a.rs"));
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:51.948443
+ Revised: 	2026/12/27 03:43:36.116456
*/

//! A conversation carried over to another engine: the new session's state goes on from the old
//! one's, after a line that says where the conversation moved.
//!
//! Doesn't own: what the new engine is told of it (`handoff.rs`) or when it happens
//! (`engine_switch.rs`).

use crate::{AgentMessage, AgentSnapshot, MessageRole, texts::conversation as texts};
use std::{sync::Arc, time::SystemTime};

impl AgentSnapshot {
    /// Go on from `earlier`, the conversation another engine held: its messages, tool calls and
    /// changed files come first, then the line marking the switch, then this session's own.
    pub(crate) fn carry_on_from(&mut self, earlier: &AgentSnapshot) {
        let marker = AgentMessage {
            started: Some(SystemTime::now()),
            ..AgentMessage::new(MessageRole::Switch, self.switch_line())
        };
        let shift = earlier.messages.len() + 1;
        let own_messages = std::mem::replace(&mut self.messages, earlier.messages.clone());
        self.messages.push(Arc::new(marker));
        self.messages.extend(own_messages);
        let own_calls = std::mem::replace(&mut self.tool_calls, earlier.tool_calls.clone());
        self.tool_calls
            .extend(own_calls.into_iter().map(|mut call| {
                Arc::make_mut(&mut call).after_message += shift;
                call
            }));
        let own_files = std::mem::replace(&mut self.changed_files, earlier.changed_files.clone());
        for file in own_files {
            if !self.changed_files.contains(&file) {
                self.changed_files.push(file);
            }
        }
        self.reviewed_files = earlier.reviewed_files.clone();
    }

    /// "Switched to GPT-5 · ChatGPT": the model this session runs and the name its engine's models
    /// go by.
    pub fn switch_line(&self) -> String {
        let engine = self.provider.models_name();
        match self.model_option() {
            Some(model) => texts::switched_to_model(model.current_name(), engine),
            None => texts::switched(engine),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{AgentMessage, AgentSnapshot, MessageRole, Provider, ToolCall};
    use std::{path::PathBuf, sync::Arc};

    fn snapshot(provider: Provider, said: &[(MessageRole, &str)]) -> AgentSnapshot {
        let mut snapshot = AgentSnapshot::new(provider);
        snapshot.messages = said
            .iter()
            .map(|(role, text)| Arc::new(AgentMessage::new(*role, *text)))
            .collect();
        snapshot
    }

    #[test]
    fn unit_the_old_conversation_comes_first_then_the_marker_then_the_new_one() {
        let mut earlier = snapshot(
            Provider::Claude,
            &[(MessageRole::User, "hi"), (MessageRole::Agent, "hello")],
        );
        earlier.tool_calls = vec![Arc::new(ToolCall {
            id: "old".into(),
            after_message: 1,
            ..ToolCall::default()
        })];
        earlier.changed_files = vec![PathBuf::from("a.rs")];
        let mut later = snapshot(Provider::Codex, &[(MessageRole::Notice, "own")]);
        later.tool_calls = vec![Arc::new(ToolCall {
            id: "new".into(),
            after_message: 1,
            ..ToolCall::default()
        })];
        later.changed_files = vec![PathBuf::from("a.rs"), PathBuf::from("b.rs")];
        later.carry_on_from(&earlier);
        let roles: Vec<_> = later.messages.iter().map(|message| message.role).collect();
        assert_eq!(
            roles,
            [
                MessageRole::User,
                MessageRole::Agent,
                MessageRole::Switch,
                MessageRole::Notice
            ]
        );
        assert_eq!(later.messages[2].text, "Switched to ChatGPT");
        assert!(later.messages[2].started.is_some(), "the switch has a time");
        let after: Vec<_> = later
            .tool_calls
            .iter()
            .map(|call| call.after_message)
            .collect();
        assert_eq!(after, [1, 4], "the new calls stay after the new messages");
        assert_eq!(
            later.changed_files,
            [PathBuf::from("a.rs"), PathBuf::from("b.rs")]
        );
    }

    #[test]
    fn unit_the_marker_is_kept_with_the_conversation_when_it_is_saved() {
        let earlier = snapshot(Provider::Claude, &[(MessageRole::User, "hi")]);
        let mut later = snapshot(Provider::Gemini, &[]);
        later.carry_on_from(&earlier);
        let saved = serde_json::to_string(&later).unwrap();
        let restored: AgentSnapshot = serde_json::from_str(&saved).unwrap();
        assert_eq!(restored.messages[1].role, MessageRole::Switch);
        assert_eq!(restored.messages[1].text, "Switched to Gemini");
        assert_eq!(restored.messages[1].started, later.messages[1].started);
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 01:04:21.991473
+ Revised: 	2026/12/02 16:35:30.991831
*/

//! The one table of every action a key can run, grouped as Settings › Keyboard lists them.

use crate::actions::{
    CloseTab, DefaultTextSize, FocusComposer, FocusLastMessage, LargerText, MentionInAgent,
    NewAgent, NewChat, NextAgentNeedingYou, NextTab, OpenProject, OpenSettings, PreviousTab, Quit,
    RefreshProject, ReopenClosedSession, SelectAgent1, SelectAgent2, SelectAgent3, SelectAgent4,
    SelectAgent5, SelectAgent6, SelectAgent7, SelectAgent8, SelectAgent9, ShowAllAgents,
    ShowChanges, ShowFiles, SmallerText, SplitEditorRight, ToggleAgents, ToggleFocusView,
    ToggleMarkdownPreview, ToggleReview, ToggleTerminal, ToggleWideReview,
};
use gpui::KeyBinding;

/// The headings Settings › Keyboard groups the actions under, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Agents,
    Layout,
    Review,
    Editor,
    Terminal,
    TextSize,
    Window,
}

impl Group {
    pub const ALL: [Self; 7] = [
        Self::Agents,
        Self::Layout,
        Self::Review,
        Self::Editor,
        Self::Terminal,
        Self::TextSize,
        Self::Window,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Agents => "Agents",
            Self::Layout => "Layout",
            Self::Review => "Review",
            Self::Editor => "Editor",
            Self::Terminal => "Terminal",
            Self::TextSize => "Text size",
            Self::Window => "Window",
        }
    }
}

/// An action a key can run.
pub struct Shortcut {
    /// The name the settings file stores it under.
    pub key: &'static str,
    /// What it does, as Settings › Keyboard lists it.
    pub name: &'static str,
    pub group: Group,
    /// Its keys on Windows and Linux, and on macOS, in GPUI's form ("ctrl-shift-a").
    pub(super) others: &'static [&'static str],
    pub(super) mac: &'static [&'static str],
    /// The binding that runs it with `keys`, which must parse.
    pub bind: fn(&str) -> KeyBinding,
}

impl Shortcut {
    /// The keys it runs with until the user changes them, on this platform.
    pub fn defaults(&self) -> Vec<String> {
        let keys = if cfg!(target_os = "macos") {
            self.mac
        } else {
            self.others
        };
        keys.iter().map(|&key| key.to_owned()).collect()
    }
}

/// The action stored as `key`, if Orin has one.
pub fn shortcut(key: &str) -> Option<&'static Shortcut> {
    SHORTCUTS.iter().find(|shortcut| shortcut.key == key)
}

macro_rules! shortcuts {
    ($($key:literal, $name:literal, $group:ident, $action:ident, [$($o:literal),*], [$($m:literal),*];)*) => {
        /// Every action a key can run, in the order Settings › Keyboard lists them.
        pub static SHORTCUTS: &[Shortcut] = &[$(Shortcut {
            key: $key,
            name: $name,
            group: Group::$group,
            others: &[$($o),*],
            mac: &[$($m),*],
            bind: |keys| KeyBinding::new(keys, $action, None),
        }),*];
    };
}

shortcuts! {
    "new_agent", "Start an agent", Agents, NewAgent, ["ctrl-n"], ["cmd-n"];
    "new_chat", "Start a chat in its own window", Agents, NewChat, ["ctrl-shift-n"], ["cmd-shift-n"];
    "next_agent_needing_you", "Go to the next agent that needs you", Agents, NextAgentNeedingYou, ["ctrl-j"], ["cmd-j"];
    "show_all_agents", "Show All agents", Agents, ShowAllAgents, ["ctrl-shift-a"], ["cmd-shift-a"];
    "reopen_closed_session", "Reopen the closed session", Agents, ReopenClosedSession, ["ctrl-shift-t"], ["cmd-shift-t"];
    "focus_composer", "Go to the message box and back", Agents, FocusComposer, ["ctrl-shift-i"], ["cmd-escape"];
    "focus_last_message", "Go to the last message", Agents, FocusLastMessage, [], [];
    "toggle_focus_view", "Show only messages and replies (focus view)", Agents, ToggleFocusView, ["ctrl-alt-f"], ["ctrl-alt-f"];
    "select_agent_1", "Select agent 1", Agents, SelectAgent1, ["ctrl-1"], ["cmd-1"];
    "select_agent_2", "Select agent 2", Agents, SelectAgent2, ["ctrl-2"], ["cmd-2"];
    "select_agent_3", "Select agent 3", Agents, SelectAgent3, ["ctrl-3"], ["cmd-3"];
    "select_agent_4", "Select agent 4", Agents, SelectAgent4, ["ctrl-4"], ["cmd-4"];
    "select_agent_5", "Select agent 5", Agents, SelectAgent5, ["ctrl-5"], ["cmd-5"];
    "select_agent_6", "Select agent 6", Agents, SelectAgent6, ["ctrl-6"], ["cmd-6"];
    "select_agent_7", "Select agent 7", Agents, SelectAgent7, ["ctrl-7"], ["cmd-7"];
    "select_agent_8", "Select agent 8", Agents, SelectAgent8, ["ctrl-8"], ["cmd-8"];
    "select_agent_9", "Select agent 9", Agents, SelectAgent9, ["ctrl-9"], ["cmd-9"];
    "mention_in_agent", "Mention the file in the agent's message", Agents, MentionInAgent, ["alt-k"], ["alt-k"];
    "toggle_agents", "Show or hide the side region", Layout, ToggleAgents, ["ctrl-b"], ["cmd-b"];
    "toggle_review", "Show or hide the review", Layout, ToggleReview, ["ctrl-alt-b"], ["alt-cmd-b"];
    "toggle_wide_review", "Widen the review over the conversation", Layout, ToggleWideReview, ["ctrl-shift-enter"], ["cmd-shift-enter"];
    "show_changes", "Show Changes", Review, ShowChanges, ["ctrl-shift-g"], ["cmd-shift-g"];
    "show_files", "Show Files", Review, ShowFiles, ["ctrl-shift-e"], ["cmd-shift-e"];
    "refresh_project", "Refresh the project", Review, RefreshProject, ["ctrl-shift-r"], ["ctrl-shift-r"];
    "next_tab", "Show the next tab", Editor, NextTab, ["ctrl-pagedown"], ["alt-cmd-right"];
    "previous_tab", "Show the previous tab", Editor, PreviousTab, ["ctrl-pageup"], ["alt-cmd-left"];
    "close_tab", "Close the tab", Editor, CloseTab, ["ctrl-w"], ["cmd-w"];
    "split_editor_right", "Split the editor right", Editor, SplitEditorRight, ["ctrl-\\"], ["cmd-\\"];
    "toggle_markdown_preview", "Preview Markdown or edit its source", Editor, ToggleMarkdownPreview, ["ctrl-shift-v"], ["cmd-shift-v"];
    "toggle_terminal", "Show or hide the terminal", Terminal, ToggleTerminal, ["ctrl-`"], ["ctrl-`"];
    "larger_text", "Larger text", TextSize, LargerText, ["ctrl-=", "ctrl-+"], ["cmd-=", "cmd-+"];
    "smaller_text", "Smaller text", TextSize, SmallerText, ["ctrl--"], ["cmd--"];
    "default_text_size", "Default text size", TextSize, DefaultTextSize, ["ctrl-0"], ["cmd-0"];
    "open_project", "Open a project", Window, OpenProject, ["ctrl-shift-o"], ["cmd-shift-o"];
    "open_settings", "Open Settings", Window, OpenSettings, ["ctrl-,"], ["cmd-,"];
    "quit", "Quit Orin", Window, Quit, ["ctrl-shift-q"], ["cmd-q"];
}

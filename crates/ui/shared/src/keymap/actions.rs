/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 01:04:21.991473
+ Revised: 	2026/12/27 03:40:24.949034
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
use crate::texts::keymap as texts;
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
            Self::Agents => texts::group_agents(),
            Self::Layout => texts::group_layout(),
            Self::Review => texts::group_review(),
            Self::Editor => texts::group_editor(),
            Self::Terminal => texts::group_terminal(),
            Self::TextSize => texts::group_text_size(),
            Self::Window => texts::group_window(),
        }
    }
}

/// An action a key can run.
pub struct Shortcut {
    /// The name the settings file stores it under.
    pub key: &'static str,
    /// The text that says what it does.
    name: fn() -> &'static str,
    pub group: Group,
    /// Its keys on Windows and Linux, and on macOS, in GPUI's form ("ctrl-shift-a").
    pub(super) others: &'static [&'static str],
    pub(super) mac: &'static [&'static str],
    /// The binding that runs it with `keys`, which must parse.
    pub bind: fn(&str) -> KeyBinding,
}

impl Shortcut {
    /// What it does, as Settings › Keyboard lists it, in the language in use.
    pub fn name(&self) -> &'static str {
        (self.name)()
    }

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
    ($($key:literal, $name:ident, $group:ident, $action:ident, [$($o:literal),*], [$($m:literal),*];)*) => {
        /// Every action a key can run, in the order Settings › Keyboard lists them.
        pub static SHORTCUTS: &[Shortcut] = &[$(Shortcut {
            key: $key,
            name: texts::$name,
            group: Group::$group,
            others: &[$($o),*],
            mac: &[$($m),*],
            bind: |keys| KeyBinding::new(keys, $action, None),
        }),*];
    };
}

shortcuts! {
    "new_agent", new_agent, Agents, NewAgent, ["ctrl-n"], ["cmd-n"];
    "new_chat", new_chat, Agents, NewChat, ["ctrl-shift-n"], ["cmd-shift-n"];
    "next_agent_needing_you", next_agent_needing_you, Agents, NextAgentNeedingYou, ["ctrl-j"], ["cmd-j"];
    "show_all_agents", show_all_agents, Agents, ShowAllAgents, ["ctrl-shift-a"], ["cmd-shift-a"];
    "reopen_closed_session", reopen_closed_session, Agents, ReopenClosedSession, ["ctrl-shift-t"], ["cmd-shift-t"];
    "focus_composer", focus_composer, Agents, FocusComposer, ["ctrl-shift-i"], ["cmd-escape"];
    "focus_last_message", focus_last_message, Agents, FocusLastMessage, [], [];
    "toggle_focus_view", toggle_focus_view, Agents, ToggleFocusView, ["ctrl-alt-f"], ["ctrl-alt-f"];
    "select_agent_1", select_agent_1, Agents, SelectAgent1, ["ctrl-1"], ["cmd-1"];
    "select_agent_2", select_agent_2, Agents, SelectAgent2, ["ctrl-2"], ["cmd-2"];
    "select_agent_3", select_agent_3, Agents, SelectAgent3, ["ctrl-3"], ["cmd-3"];
    "select_agent_4", select_agent_4, Agents, SelectAgent4, ["ctrl-4"], ["cmd-4"];
    "select_agent_5", select_agent_5, Agents, SelectAgent5, ["ctrl-5"], ["cmd-5"];
    "select_agent_6", select_agent_6, Agents, SelectAgent6, ["ctrl-6"], ["cmd-6"];
    "select_agent_7", select_agent_7, Agents, SelectAgent7, ["ctrl-7"], ["cmd-7"];
    "select_agent_8", select_agent_8, Agents, SelectAgent8, ["ctrl-8"], ["cmd-8"];
    "select_agent_9", select_agent_9, Agents, SelectAgent9, ["ctrl-9"], ["cmd-9"];
    "mention_in_agent", mention_in_agent, Agents, MentionInAgent, ["alt-k"], ["alt-k"];
    "toggle_agents", toggle_agents, Layout, ToggleAgents, ["ctrl-b"], ["cmd-b"];
    "toggle_review", toggle_review, Layout, ToggleReview, ["ctrl-alt-b"], ["alt-cmd-b"];
    "toggle_wide_review", toggle_wide_review, Layout, ToggleWideReview, ["ctrl-shift-enter"], ["cmd-shift-enter"];
    "show_changes", show_changes, Review, ShowChanges, ["ctrl-shift-g"], ["cmd-shift-g"];
    "show_files", show_files, Review, ShowFiles, ["ctrl-shift-e"], ["cmd-shift-e"];
    "refresh_project", refresh_project, Review, RefreshProject, ["ctrl-shift-r"], ["ctrl-shift-r"];
    "next_tab", next_tab, Editor, NextTab, ["ctrl-pagedown"], ["alt-cmd-right"];
    "previous_tab", previous_tab, Editor, PreviousTab, ["ctrl-pageup"], ["alt-cmd-left"];
    "close_tab", close_tab, Editor, CloseTab, ["ctrl-w"], ["cmd-w"];
    "split_editor_right", split_editor_right, Editor, SplitEditorRight, ["ctrl-\\"], ["cmd-\\"];
    "toggle_markdown_preview", toggle_markdown_preview, Editor, ToggleMarkdownPreview, ["ctrl-shift-v"], ["cmd-shift-v"];
    "toggle_terminal", toggle_terminal, Terminal, ToggleTerminal, ["ctrl-`"], ["ctrl-`"];
    "larger_text", larger_text, TextSize, LargerText, ["ctrl-=", "ctrl-+"], ["cmd-=", "cmd-+"];
    "smaller_text", smaller_text, TextSize, SmallerText, ["ctrl--"], ["cmd--"];
    "default_text_size", default_text_size, TextSize, DefaultTextSize, ["ctrl-0"], ["cmd-0"];
    "open_project", open_project, Window, OpenProject, ["ctrl-shift-o"], ["cmd-shift-o"];
    "open_settings", open_settings, Window, OpenSettings, ["ctrl-,"], ["cmd-,"];
    "quit", quit, Window, Quit, ["ctrl-shift-q"], ["cmd-q"];
}

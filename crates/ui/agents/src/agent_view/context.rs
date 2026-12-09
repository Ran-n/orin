//! What goes with a message besides what is written, as the Claude Code extension's
//! `attachOpenFile` and `attachSelection` send it: the file open in the editor, as a link, and the
//! lines selected in it, embedded for an agent that takes embedded context and quoted otherwise.
//!
//! Doesn't own: which document is open (the workspace sets it), how the chip is drawn
//! (`agent_layout/context_chip.rs`) or the blocks themselves (`orin_agents::mentions`).

use super::{AgentView, mentions::mention_text};
use crate::shell_data::OpenDocument;
use gpui::{App, Context, Window};
use orin_agents::{
    Prompt, ResourceLink,
    mentions::{self, EmbeddedText, Lines, MAX_SELECTION_BYTES, SelectedLines},
};
use std::{path::PathBuf, rc::Rc};

/// Settings › Agents' choices of what goes with a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SendChoices {
    pub open_file: bool,
    pub selection: bool,
}

/// Reads Settings › Agents' choices when a message is written.
pub type ChoicesSetting = Rc<dyn Fn(&App) -> SendChoices>;

/// The open document as the conversation knows it, and the chip's ×.
pub struct OpenContext {
    pub document: Option<OpenDocument>,
    /// The document whose chip × took out of the next message.
    left_out: Option<PathBuf>,
    pub setting: ChoicesSetting,
}

impl Default for OpenContext {
    fn default() -> Self {
        Self {
            document: None,
            left_out: None,
            setting: Rc::new(|_| SendChoices {
                open_file: true,
                selection: true,
            }),
        }
    }
}

/// What the chip says goes with the next message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SentContext {
    /// The open file relative to the project, with forward slashes.
    pub name: String,
    /// The file goes as a link of its own.
    pub file: bool,
    /// The selected lines, and their text unless it is over `MAX_SELECTION_BYTES`.
    pub selection: Option<(Lines, Option<String>)>,
}

impl SentContext {
    /// The selection is too long to send: only its line numbers go.
    pub fn too_long(&self) -> bool {
        matches!(self.selection, Some((_, None)))
    }
}

/// What the box says when a selection goes as its line numbers only.
pub const TOO_LONG: &str = "The selection is too long to send; the agent gets its line numbers";

impl AgentView {
    /// The document open in the editor group last used, or none.
    pub fn set_open_document(&mut self, document: Option<OpenDocument>, cx: &mut Context<Self>) {
        let context = &mut self.context;
        if context.document == document {
            return;
        }
        let path = document.as_ref().map(|document| &document.path);
        if context.left_out.as_ref() != path {
            context.left_out = None;
        }
        context.document = document;
        cx.notify();
    }

    /// The chip's ×: the open document stays out of the next message only.
    pub fn leave_out_open_document(&mut self, cx: &mut Context<Self>) {
        self.context.left_out = self.context.document.as_ref().map(|open| open.path.clone());
        cx.notify();
    }

    /// The next message was sent: a document left out goes with the one after.
    pub(super) fn context_sent(&mut self) {
        self.context.left_out = None;
    }

    /// What goes with the next message besides its text, as Settings › Agents choose; `None`
    /// without an open document, once its × is pressed, or with nothing chosen to send.
    pub fn sent_context(&self, cx: &App) -> Option<SentContext> {
        let document = self.context.document.as_ref()?;
        if self.context.left_out.as_ref() == Some(&document.path) {
            return None;
        }
        let choices = (self.context.setting)(cx);
        let selection = document
            .lines
            .and_then(|(first, last)| Lines::new(first, last))
            .filter(|_| choices.selection)
            .map(|lines| (lines, document.selected.clone()));
        if !choices.open_file && selection.is_none() {
            return None;
        }
        Some(SentContext {
            name: document.path.to_string_lossy().replace('\\', "/"),
            file: choices.open_file,
            selection,
        })
    }

    /// Add what `context` says to `prompt`: the file's link, unless the text already mentions it,
    /// and the selection, embedded when the agent takes it and quoted otherwise.
    pub(super) fn add_context(&self, prompt: &mut Prompt, context: Option<SentContext>) {
        let Some(context) = context else {
            return;
        };
        if context.file {
            self.add_link(prompt, &context.name);
        }
        let Some((lines, text)) = context.selection else {
            return;
        };
        let selected = SelectedLines {
            name: context.name,
            lines,
            text: text.unwrap_or_default(),
        };
        if selected.text.is_empty() || selected.text.len() > MAX_SELECTION_BYTES {
            // Too long (or nothing to quote): the lines go as a link to them.
            self.add_link(prompt, &selected.mention());
            return;
        }
        let ranged = mentions::link_to(&self.root, &selected.mention());
        match ranged.filter(|_| self.snapshot.prompt_embedded) {
            Some(ResourceLink { uri, .. }) => prompt.embedded.push(EmbeddedText {
                uri,
                text: selected.text,
            }),
            None => prompt.quoted.push(selected.quoted()),
        }
    }

    fn add_link(&self, prompt: &mut Prompt, name: &str) {
        let Some(link) = mentions::link_to(&self.root, name) else {
            tracing::debug!(target: "orin::agents", "the open file is no longer in the project; not linked");
            return;
        };
        if !prompt.links.iter().any(|seen| seen.uri == link.uri) {
            prompt.links.push(link);
        }
    }

    /// Alt+K, or Mention in agent message: put `@src/app.rs#5-10 ` at the caret (after a space
    /// when it follows a word) and move the keyboard to the message box.
    pub fn insert_mention(&mut self, mention: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut inserted = mention_text(mention);
        self.composer.update(cx, |editor, cx| {
            let range = editor.buffer().selection();
            let before = editor.buffer().text()[..range.start].chars().next_back();
            if before.is_some_and(|character| !character.is_whitespace()) {
                inserted.insert(0, ' ');
            }
            editor.replace(range, &inserted, cx);
            editor.anchor = editor.buffer().selection().end;
        });
        window.focus(&self.composer.read(cx).focus);
        cx.notify();
    }
}

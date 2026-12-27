/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:43:35.350775
+ Revised: 	2026/12/27 04:04:01.545270
*/

//! Structured conversation state; the agent's terminal screen is never parsed.

pub mod attaching;
#[cfg(all(test, feature = "test-support"))]
mod attaching_tests;
#[cfg(all(test, feature = "test-support"))]
mod command_keys_tests;
mod command_menu;
pub mod commands;
#[cfg(all(test, feature = "test-support"))]
pub(crate) mod component_tests;
pub mod context;
#[cfg(all(test, feature = "test-support"))]
mod context_tests;
mod drafts;
#[cfg(all(test, feature = "test-support"))]
mod keyboard_tests;
#[cfg(all(test, feature = "test-support"))]
mod mention_keys_tests;
pub mod mention_menu;
pub mod mentions;
pub mod pictures;
#[cfg(all(test, feature = "test-support"))]
mod pictures_tests;
pub mod queue;
#[cfg(all(test, feature = "test-support"))]
mod queue_tests;
#[cfg(all(test, feature = "test-support"))]
mod reading_tests;
mod redraw;
mod replies;
mod requests;
pub mod review;
pub mod row_focus;
#[cfg(all(test, feature = "test-support"))]
mod row_focus_tests;
pub mod save_gate;
#[cfg(all(test, feature = "test-support"))]
mod save_gate_tests;
pub mod send_keys;
#[cfg(all(test, feature = "test-support"))]
mod send_keys_tests;
mod sending;
mod status;
pub mod switching;
#[cfg(test)]
mod tests;
#[cfg(all(test, feature = "test-support"))]
mod tool_call_tests;
mod transcript;
pub mod undo;
#[cfg(all(test, feature = "test-support"))]
mod undo_disk_tests;
#[cfg(all(test, feature = "test-support"))]
mod undo_tests;
pub use sending::waits_in_queue;
pub use status::{status_color, status_label};
pub use switching::{Switch, SwitchTarget};

use super::{
    agent_layout::rows::{Row, rows},
    agent_panels::RequestScrolls,
    controls::Controls,
    editor::{EditorAction, TextEditor, TextValue},
};
use gpui::{App, Context, Entity, EventEmitter, ListState, prelude::*};
use orin_agents::{AgentSession, AgentSnapshot, AgentStatus};
use orin_markdown::Parsed;
use replies::parsed_replies;
use requests::{AUTHENTICATE, CANCEL, PERMISSION, Request};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

#[derive(Clone)]
pub enum AgentAction {
    /// A file the agent reported changing, by the path the agent gave.
    OpenFile(PathBuf),
    /// A project file linked from a reply, relative to the project root.
    OpenProjectFile(PathBuf),
    /// Retry moving the conversation to this model, after it failed.
    RetrySwitch(SwitchTarget),
    /// Reject was confirmed on one change: the shell checks no unsaved tab holds the file, then
    /// hands the undo back ([`AgentView::undo_change`]) or refuses it.
    UndoChange(undo::ChangeUndo),
    /// One change was undone on disk, in this project file.
    Reverted(PathBuf),
    /// A message waits for the project's open documents to be saved: the shell saves them, then
    /// says so ([`AgentView::saves_done`] or [`AgentView::saves_failed`]).
    SaveBeforeSend,
}

pub struct AgentView {
    pub session: Arc<Mutex<AgentSession>>,
    /// The project folder the agent works in; paths inside it are shown relative to it.
    pub root: PathBuf,
    pub snapshot: AgentSnapshot,
    pub composer: Entity<TextEditor>,
    pub controls: Controls,
    /// The conversation's virtual list: it lays out only the rows on screen.
    pub list: ListState,
    /// The rows the list holds, in step with `snapshot` and `replies`.
    pub rows: Vec<Row>,
    pub error: Option<String>,
    /// Each message's reply parsed as Markdown, in step with `snapshot.messages`; empty for the
    /// user's own messages and reasoning, which are shown as written.
    pub replies: Vec<Parsed>,
    /// What the user opened in the conversation: reasoning (`thought-<index>`), tool runs
    /// (`run-<after message>`), calls (`call-<id>`) and whole outputs (`out-<id>`).
    pub open: std::collections::HashSet<String>,
    /// The model, effort and mode pickers drawn inside the message box, when the place that
    /// shows this conversation offers them.
    pub chips: Option<gpui::AnyView>,
    /// How the conversation greets before anything is said: as a project's agent or a chat.
    pub greeting: crate::agent_layout::Greeting,
    /// How far each approval request waiting is scrolled.
    pub request_scrolls: RequestScrolls,
    /// Messages sent while the agent worked, waiting to go out in order.
    pub queue: queue::PromptQueue,
    /// Images attached to the message being written.
    pub attached: Vec<orin_agents::ImageAttachment>,
    /// How many images were pasted in this conversation, to name the next one.
    pasted: usize,
    /// Each image shown, ready to draw: a sent one only while it is on screen.
    pub pictures: pictures::Pictures,
    /// Where the view is in sending: a message gone since the last snapshot, one held for the
    /// open documents' saves.
    pub sending: save_gate::Sending,
    /// When the conversation was last redrawn for new text, and the redraw waiting for its turn.
    redraw: redraw::Redraw,
    /// The slash-command menu's highlight and the choices made for the current draft.
    pub command_menu: commands::CommandMenu,
    /// How far the command menu is scrolled, moved to keep the highlighted row in view.
    pub command_scroll: gpui::ScrollHandle,
    /// The project's files for `@` mentions, and the mention menu's choices.
    pub mentions: mention_menu::Mentions,
    /// The open document, which goes with the next message as Settings › Agents choose.
    pub context: context::OpenContext,
    /// Where the conversation is in moving to another engine.
    pub switch: Switch,
    /// What the developer made of each change, by Accept and Reject in the conversation.
    pub decisions: undo::Decisions,
    /// Reads Settings › Agents' threshold for the context meter beside Send.
    pub meter_from: crate::agent_layout::context_meter::MeterSetting,
    /// The conversation row with the keyboard, after Go to the last message.
    pub row_focus: row_focus::RowFocus,
    /// Reads Settings › Agents: the send key and what Escape does.
    pub chat_from: send_keys::ChatSetting,
    /// Settings › Agents as the view last read them: the send key, Escape, scrolling and pinning.
    pub chat: orin_settings::AgentChat,
    /// Where the conversation is in being read: following a sent message, the message pinned,
    /// and the redraw at midnight for the day lines.
    pub reading: transcript::Reading,
}

impl AgentView {
    pub fn new(
        session: Arc<Mutex<AgentSession>>,
        root: PathBuf,
        controls: Controls,
        cx: &mut Context<Self>,
    ) -> Self {
        let snapshot = session
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .snapshot();
        let composer = Self::composer(&snapshot, controls.clone(), cx);
        let replies = parsed_replies(&[], Vec::new(), &snapshot.messages);
        let rows = rows(&snapshot, &replies);
        Self {
            session,
            root,
            snapshot,
            composer,
            controls,
            list: Self::followed_list(rows.len(), cx),
            rows,
            error: None,
            replies,
            open: Default::default(),
            chips: None,
            greeting: Default::default(),
            request_scrolls: Default::default(),
            queue: Default::default(),
            attached: Vec::new(),
            pasted: 0,
            pictures: Default::default(),
            sending: Default::default(),
            redraw: redraw::Redraw::default(),
            command_menu: Default::default(),
            command_scroll: Default::default(),
            mentions: Default::default(),
            context: Default::default(),
            switch: Switch::Idle,
            decisions: Default::default(),
            meter_from: crate::agent_layout::context_meter::default_setting(),
            row_focus: Default::default(),
            chat_from: send_keys::default_chat(),
            chat: Default::default(),
            reading: Default::default(),
        }
    }

    /// The box the user writes in; Enter there sends the message.
    fn composer(
        snapshot: &AgentSnapshot,
        controls: Controls,
        cx: &mut Context<Self>,
    ) -> Entity<TextEditor> {
        let placeholder = status::placeholder(snapshot.status, orin_settings::SendKey::default());
        let composer = cx.new(|cx| {
            let mut editor = TextEditor::prompt("agent-prompt", controls, cx);
            editor.placeholder = placeholder;
            editor.takes_images = true;
            editor
        });
        cx.observe(&composer, |view, _, cx| {
            view.draft_changed(cx);
            cx.notify();
        })
        .detach();
        cx.subscribe(&composer, |view, _, action, cx| match action {
            EditorAction::Submit => view.send_prompt(cx),
            EditorAction::PastedImage(image) => view.attach_pasted(image, cx),
            EditorAction::Save | EditorAction::FindChanged(_) => {}
        })
        .detach();
        composer
    }

    pub fn poll(&mut self, cx: &mut Context<Self>) {
        self.sync_chat(cx);
        // On every look, not only with news: the language may have changed.
        self.sync_placeholder(cx);
        self.redraw_at_midnight(cx);
        let Ok(session) = self.session.try_lock() else {
            return;
        };
        let changed = session.changed_snapshot(&self.snapshot);
        drop(session);
        let Some(snapshot) = changed else {
            return;
        };
        self.take_snapshot(snapshot);
        self.sync_placeholder(cx);
        self.send_queued(cx);
        self.forget_unshown_pictures();
        self.redraw_soon(cx);
    }

    /// A message is typed in the box or waits in the queue, not sent yet.
    pub fn has_draft(&self, cx: &App) -> bool {
        !self.queue.is_empty() || !self.draft(cx).is_blank()
    }

    /// Drop the decoded pictures of images in memory no longer in the draft, the queue or the
    /// conversation; a sent image's picture goes as soon as it is off screen
    /// ([`pictures::Pictures::release_undrawn`]).
    fn forget_unshown_pictures(&self) {
        let sent = self
            .snapshot
            .messages
            .iter()
            .flat_map(|message| &message.attachments);
        let queued = self.queue.messages().flat_map(|draft| &draft.images);
        self.pictures
            .keep_only(sent.chain(queued).chain(&self.attached));
    }

    /// What went wrong, for the strip above the message box: why a click did nothing, else the
    /// session's own error. A session that has ended says why, whatever was clicked before.
    pub fn shown_error(&self) -> Option<&str> {
        let own = self.snapshot.error.as_deref();
        let clicked = self.error.as_deref();
        if self.snapshot.status == AgentStatus::Failed {
            return own.or(clicked);
        }
        clicked.or(own)
    }

    /// Ask the session for something; `false` when it couldn't be asked, with the reason shown.
    fn ask(
        &mut self,
        request: &Request,
        action: impl FnOnce(&AgentSession) -> anyhow::Result<()>,
    ) -> bool {
        let result = match self.session.try_lock() {
            Ok(session) => action(&session).map_err(|error| {
                tracing::warn!(%error, "{}", request.log);
                orin_agents::sentence(&error)
            }),
            Err(_) => Err((request.busy)().to_owned()),
        };
        // A request that was taken makes the last refusal old news.
        self.error = result.err();
        self.error.is_none()
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        self.ask(&CANCEL, AgentSession::cancel);
        cx.notify();
    }

    pub fn permission(&mut self, request: &str, option: Option<&str>, cx: &mut Context<Self>) {
        self.ask(&PERMISSION, |session| {
            session.respond_permission(request, option)
        });
        cx.notify();
    }

    pub fn authenticate(&mut self, method: &str, cx: &mut Context<Self>) {
        self.ask(&AUTHENTICATE, |session| session.authenticate(method));
        cx.notify();
    }
}

impl EventEmitter<AgentAction> for AgentView {}

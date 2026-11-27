// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:43:35.350775
//+ Revised: 	2026/11/26 15:30:44.690712
// -----------------------------------------------------------------------------

//! Structured conversation state; the agent's terminal screen is never parsed.

#[cfg(all(test, feature = "test-support"))]
mod component_tests;
#[cfg(all(test, feature = "test-support"))]
mod keyboard_tests;
mod redraw;
mod replies;
mod requests;
mod status;
#[cfg(test)]
mod tests;
#[cfg(all(test, feature = "test-support"))]
mod tool_call_tests;
mod transcript;
pub use status::{status_color, status_label};

use super::{
    agent_layout::rows::{Row, rows},
    agent_panels::RequestScrolls,
    controls::Controls,
    editor::{EditorAction, TextEditor, TextValue},
};
use gpui::{App, Context, Entity, EventEmitter, ListState, prelude::*};
use orin_agents::{AgentSession, AgentSnapshot, AgentStatus};
use orin_editor::EditorBuffer;
use orin_markdown::Parsed;
use replies::parsed_replies;
use requests::{AUTHENTICATE, CANCEL, PERMISSION, PROMPT, Request};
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
    /// How far each approval request waiting is scrolled.
    pub request_scrolls: RequestScrolls,
    /// When the conversation was last redrawn for new text, and the redraw waiting for its turn.
    redraw: redraw::Redraw,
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
            list: transcript::list(rows.len()),
            rows,
            error: None,
            replies,
            open: Default::default(),
            chips: None,
            request_scrolls: Default::default(),
            redraw: redraw::Redraw::default(),
        }
    }

    /// The box the user writes in; Enter there sends the message.
    fn composer(
        snapshot: &AgentSnapshot,
        controls: Controls,
        cx: &mut Context<Self>,
    ) -> Entity<TextEditor> {
        let placeholder = status::placeholder(snapshot.status);
        let composer = cx.new(|cx| {
            let mut editor = TextEditor::prompt("agent-prompt", controls, cx);
            editor.placeholder = placeholder;
            editor
        });
        cx.observe(&composer, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&composer, |view, _, action, cx| {
            if matches!(action, EditorAction::Submit) {
                view.send_prompt(cx);
            }
        })
        .detach();
        composer
    }

    pub fn poll(&mut self, cx: &mut Context<Self>) {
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
        self.redraw_soon(cx);
    }

    /// A message is typed in the box and not sent yet.
    pub fn has_draft(&self, cx: &App) -> bool {
        !self.composer.read(cx).buffer().text().trim().is_empty()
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
                error.to_string()
            }),
            Err(_) => Err(request.busy.to_owned()),
        };
        // A request that was taken makes the last refusal old news.
        self.error = result.err();
        self.error.is_none()
    }

    pub fn send_prompt(&mut self, cx: &mut Context<Self>) {
        if self.snapshot.status != AgentStatus::Ready {
            return;
        }
        let text = self.composer.read(cx).buffer().text().to_owned();
        if text.trim().is_empty() {
            return;
        }
        if self.ask(&PROMPT, |session| session.prompt(&text)) {
            self.composer.update(cx, |editor, cx| {
                editor.value = TextValue::Prompt(EditorBuffer::new(String::new()));
                cx.notify();
            });
        }
        cx.notify();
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

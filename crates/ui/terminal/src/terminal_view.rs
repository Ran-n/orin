/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:29:21.390733
+ Revised: 	2026/12/23 17:25:54.696725
*/

//! One shell's screen: what it shows, and the input on its way to it.
//!
//! Doesn't own: the shell itself (`orin-terminal`), or when one starts (`terminal_panel`).

mod paint;
mod resize;
#[cfg(all(test, feature = "test-support"))]
pub(crate) mod tests;

use super::{
    controls::{self, Controls},
    theme,
    widgets::error_strip,
};
use gpui::{Bounds, Context, FocusHandle, MouseButton, Pixels, Window, prelude::*, rgb};
use orin_terminal::{MAX_WRITE_BYTES, Session, TerminalSnapshot};
use std::sync::{Arc, Mutex};

/// The size a terminal is taken to have before its pane is measured.
const START_SIZE: (u16, u16) = (24, 80);
/// The most typed or pasted input kept while the shell catches up.
const MAX_PENDING_INPUT: usize = 4 * 1024 * 1024;
const INPUT_FULL: &str = "The terminal is catching up. Wait before pasting more text.";
const INPUT_TOO_LARGE: &str = "This text is larger than the 4 MiB a terminal takes at once. Paste it in parts, or put it in a file.";
/// What a failure of the session itself means; its cause is in the log.
const SESSION_FAILED: &str = "The terminal stopped working. Start a new shell.";
const INPUT_FAILED: &str =
    "Input could not be sent. The session may have ended or still be catching up.";

pub struct TerminalView {
    pending_input: Vec<u8>,
    pub session: Arc<Mutex<Session>>,
    pub snapshot: TerminalSnapshot,
    pub focus: FocusHandle,
    pub bounds: Option<Bounds<Pixels>>,
    pub composition: String,
    pub error: Option<String>,
    /// That the shell couldn't take its pane's size, kept apart from [`Self::error`] so a key the
    /// shell takes doesn't clear it; only a size it takes does.
    resize_notice: Option<&'static str>,
    pub controls: Controls,
    pub id: String,
    /// Where the screen was last taken from the session, and the size the shell was told.
    sync: ScreenSync,
}

/// The session's screen generation the snapshot was taken at, and the rows and columns the shell
/// was last told it has.
struct ScreenSync {
    generation: u64,
    dimensions: (u16, u16),
    /// The size its pane now has, while the shell still has to be told.
    wanted: Option<(u16, u16)>,
}

impl ScreenSync {
    /// The sync for a snapshot taken at `generation`, before the pane has been measured.
    fn taken_at(generation: u64) -> Self {
        Self {
            generation,
            dimensions: START_SIZE,
            wanted: None,
        }
    }
}

/// The session's current screen and its generation, read under its lock.
fn read_session(session: &Mutex<Session>) -> (TerminalSnapshot, u64) {
    let session = session.lock().unwrap_or_else(|poison| poison.into_inner());
    (session.snapshot(), session.generation())
}

/// Take from the front of `pending` what `write` accepts, in chunks as large as one write may be;
/// `write` answers `false` when the shell must catch up first.
fn write_chunks<E>(
    pending: &mut Vec<u8>,
    mut write: impl FnMut(&[u8]) -> Result<bool, E>,
) -> Result<(), E> {
    let mut written = 0;
    while written < pending.len() {
        let end = pending.len().min(written + MAX_WRITE_BYTES);
        if !write(&pending[written..end])? {
            break;
        }
        written = end;
    }
    pending.drain(..written);
    Ok(())
}

impl TerminalView {
    pub fn new(
        session: Arc<Mutex<Session>>,
        controls: Controls,
        id: String,
        cx: &mut Context<Self>,
    ) -> Self {
        let (snapshot, generation) = read_session(&session);
        Self {
            pending_input: Vec::new(),
            session,
            snapshot,
            focus: cx.focus_handle(),
            bounds: None,
            composition: String::new(),
            error: None,
            resize_notice: None,
            controls,
            id,
            sync: ScreenSync::taken_at(generation),
        }
    }

    pub fn running(&self) -> bool {
        self.snapshot.running
    }

    /// Hand the shell the input it still has to take, for a terminal nobody sees: its screen is
    /// read once it is shown again.
    pub(crate) fn poll_unseen(&mut self, cx: &mut Context<Self>) {
        self.flush_input(cx);
    }

    pub fn poll(&mut self, cx: &mut Context<Self>) {
        // First the size: a long paste fills the queue again each time it has room.
        self.resize_session(cx);
        self.flush_input(cx);
        let Ok(session) = self.session.try_lock() else {
            return;
        };
        // An idle terminal costs one number compared, not a copy of its screen.
        let generation = session.generation();
        if generation == self.sync.generation {
            return;
        }
        let snapshot = session.snapshot();
        drop(session);
        self.sync.generation = generation;
        if snapshot != self.snapshot {
            self.snapshot = snapshot;
            cx.notify();
        }
    }

    pub fn send(&mut self, bytes: &[u8], cx: &mut Context<Self>) {
        if self.pending_input.len() + bytes.len() > MAX_PENDING_INPUT {
            tracing::warn!(bytes = bytes.len(), "Terminal input buffer is full");
            let too_large = bytes.len() > MAX_PENDING_INPUT;
            let refused = if too_large {
                INPUT_TOO_LARGE
            } else {
                INPUT_FULL
            };
            self.error = Some(refused.into());
            cx.notify();
            return;
        }
        self.pending_input.extend_from_slice(bytes);
        self.show_live_screen();
        self.flush_input(cx);
    }

    /// Leave the history for what is being typed into, as other terminals do; a busy session keeps
    /// its place until the next key.
    pub(crate) fn show_live_screen(&self) {
        if self.snapshot.scrollback == 0 {
            return;
        }
        let back = i32::try_from(self.snapshot.scrollback).map_or(i32::MIN, |lines| -lines);
        if let Ok(session) = self.session.try_lock()
            && let Err(error) = session.scroll(back)
        {
            tracing::warn!(%error, "Terminal history failed");
        }
    }

    /// What is wrong, if anything: with the last input, the pane's size, or the session itself.
    fn notice(&self) -> Option<String> {
        let failed = self.snapshot.error.is_some();
        self.error
            .clone()
            .or_else(|| self.resize_notice.map(str::to_owned))
            .or_else(|| failed.then(|| SESSION_FAILED.into()))
    }

    /// Input, or the pane's new size, still waits for the shell, so the window should look again
    /// soon.
    pub fn catching_up(&self) -> bool {
        !self.pending_input.is_empty() || self.sync.wanted.is_some()
    }

    /// Write what is waiting, unless the session is busy; then it is tried again next tick.
    fn flush_input(&mut self, cx: &mut Context<Self>) {
        if self.pending_input.is_empty() {
            return;
        }
        let Ok(session) = self.session.try_lock() else {
            return;
        };
        let result = write_chunks(&mut self.pending_input, |chunk| session.try_write(chunk));
        drop(session);
        match result {
            Ok(()) if self.pending_input.is_empty() => self.clear_error(cx),
            Ok(()) => {}
            Err(error) => self.input_failed(error, cx),
        }
    }

    fn clear_error(&mut self, cx: &mut Context<Self>) {
        if self.error.take().is_some() {
            cx.notify();
        }
    }

    /// The shell refused the input: drop it, and say so.
    fn input_failed(&mut self, error: impl std::fmt::Display, cx: &mut Context<Self>) {
        tracing::warn!(%error, "Terminal input failed");
        self.pending_input.clear();
        self.error = Some(INPUT_FAILED.into());
        cx.notify();
    }
}

impl Render for TerminalView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focus = self.focus.clone();
        let measured = controls::measured(self.id.clone(), self.running(), &self.controls);
        theme::column()
            .id(gpui::SharedString::from(self.id.clone()))
            .relative()
            .size_full()
            .bg(rgb(theme::colors().background))
            .font_family(theme::code_font())
            .text_size(theme::scaled(theme::CODE_TEXT))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .on_mouse_down(MouseButton::Left, move |_, window, _| window.focus(&focus))
            .child(Self::terminal_canvas(cx.entity()))
            .child(measured)
            .children(self.notice().map(error_strip))
    }
}

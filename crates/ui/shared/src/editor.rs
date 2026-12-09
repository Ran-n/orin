/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:39:09.448204
+ Revised: 	2026/12/02 16:35:30.495257
*/

//! A native multiline editor reused by files and agent prompt drafts.

mod caret;
mod commands;
mod direction;
mod disk_state;
mod find;
pub mod highlight;
mod history;
mod input;
mod keys;
mod masked;
mod measure;
mod motion;
mod paint;
mod place;
mod reload;
mod reveal;
#[cfg(all(test, feature = "test-support"))]
mod tests;
mod view;

pub use caret::Place;
pub use direction::{CaretEnd, Step, Vertical, WrapSide};
pub use disk_state::DiskState;
pub use masked::{BULLET, Reveal};

use crate::{controls::Controls, drawn_scale::DrawnScale};
use gpui::{Bounds, Context, EventEmitter, FocusHandle, Pixels, ScrollHandle};
use measure::Measured;
use motion::Goal;
use orin_editor::{EditorBuffer, EditorDocument};
use orin_project::FileContent;
use orin_settings::FindSettings;
use std::ops::Range;

pub enum TextValue {
    Document(Box<EditorDocument>),
    Prompt(EditorBuffer),
}

#[derive(Clone)]
pub enum EditorAction {
    Save,
    Submit,
    /// The find query or its case toggle changed, to be remembered.
    FindChanged(FindSettings),
    /// An image was pasted into an editor that takes images (`takes_images`); its owner decides
    /// whether to attach it.
    PastedImage(gpui::Image),
}

pub struct TextEditor {
    pub value: TextValue,
    pub focus: FocusHandle,
    pub saving: bool,
    /// Whether the document still matches the disk: a conflict or a divergence, until resolved.
    pub disk: DiskState,
    pub error: Option<String>,
    pub marked: Option<Range<usize>>,
    pub bounds: Option<Bounds<Pixels>>,
    pub lines: Vec<paint::EditorLine>,
    pub id: String,
    pub controls: Controls,
    pub anchor: usize,
    pub dragging: bool,
    /// Which end of the selection the caret is; a selection dragged or extended leftwards has
    /// it at the start.
    pub caret_end: CaretEnd,
    /// Colours code by language on the highlight thread; `None` for prompts and unknown file
    /// types.
    pub highlighter: Option<highlight::Highlight>,
    /// How many rows the text takes as drawn at the last layout: its lines, plus the extra
    /// rows of a prompt's wrapped lines.
    pub visual_rows: usize,
    /// The editor's own scrolling, moved to keep the caret in view.
    pub scroll: ScrollHandle,
    /// The text size it was last drawn at, which the scrolling belongs to.
    drawn_scale: DrawnScale,
    /// The caret position last brought into view; scrolling follows the caret only when it
    /// moves, so the wheel can look elsewhere in between.
    pub shown_caret: Option<usize>,
    /// The line the text is shown from at its first layout, until then.
    opening: Option<place::Opening>,
    /// Where a wrapped line breaks, one offset is both the end of a row and the start of the
    /// next. [`WrapSide::RowStart`] when the caret was put at the start of a row (Home, a click,
    /// moving up or down), so it is drawn there and not at the end of the row above.
    pub wrap_side: WrapSide,
    /// The column Up, Down and the page keys aim for, until anything else moves the caret.
    goal: Option<Goal>,
    /// What the text measured when it last changed; see [`measure`].
    measured: Measured,
    /// The find bar, while open.
    pub find: Option<find::FindState>,
    /// The last find query and case toggle, which the next find bar starts with.
    pub last_find: FindSettings,
    /// What an empty prompt reads until the user types (its owner sets it); a file shows nothing.
    pub placeholder: &'static str,
    /// What a prompt shows after its text in the placeholder's colour while the caret is at the
    /// end, such as what a picked command takes; its owner sets it and takes it away.
    pub ghost: Option<String>,
    /// A pasted image is offered to the owner (`EditorAction::PastedImage`) instead of its text;
    /// only a prompt that sends images sets it.
    pub takes_images: bool,
    /// The key that submits a prompt: Enter unless its owner chooses Ctrl+Enter.
    pub send_key: orin_settings::SendKey,
    /// A password or recovery code: drawn as bullets, its text kept apart ([`masked`]).
    masked: Option<masked::Hidden>,
}

impl TextEditor {
    pub fn file(file: FileContent, controls: Controls, cx: &mut Context<Self>) -> Self {
        let highlighter = highlight::Highlight::for_path(&file.relative_path);
        let mut editor = Self::new(
            TextValue::Document(Box::new(EditorDocument::from_file(file))),
            "editor-input",
            controls,
            cx,
        );
        editor.highlighter = highlighter;
        editor
    }
    pub fn prompt(id: &str, controls: Controls, cx: &mut Context<Self>) -> Self {
        Self::new(
            TextValue::Prompt(EditorBuffer::new(String::new())),
            id,
            controls,
            cx,
        )
    }
    // Exception: one struct literal listing every public field. Splitting it needs a sub-struct,
    // which would change the public fields that other crates use.
    fn new(value: TextValue, id: &str, controls: Controls, cx: &mut Context<Self>) -> Self {
        Self {
            value,
            focus: cx.focus_handle().tab_stop(true),
            saving: false,
            disk: DiskState::InSync,
            error: None,
            marked: None,
            bounds: None,
            lines: vec![],
            id: id.into(),
            controls,
            anchor: 0,
            dragging: false,
            caret_end: CaretEnd::End,
            highlighter: None,
            visual_rows: 1,
            scroll: ScrollHandle::new(),
            drawn_scale: DrawnScale::default(),
            shown_caret: None,
            opening: None,
            wrap_side: WrapSide::RowEnd,
            goal: None,
            measured: Measured::default(),
            find: None,
            last_find: FindSettings::default(),
            placeholder: "",
            ghost: None,
            takes_images: false,
            send_key: orin_settings::SendKey::Enter,
            masked: None,
        }
    }
    pub fn buffer(&self) -> &EditorBuffer {
        match &self.value {
            TextValue::Document(document) => document.buffer(),
            TextValue::Prompt(buffer) => buffer,
        }
    }
    pub fn buffer_mut(&mut self) -> &mut EditorBuffer {
        match &mut self.value {
            TextValue::Document(document) => document.buffer_mut(),
            TextValue::Prompt(buffer) => buffer,
        }
    }
    pub fn document(&self) -> Option<&EditorDocument> {
        match &self.value {
            TextValue::Document(document) => Some(document),
            _ => None,
        }
    }
    pub fn dirty(&self) -> bool {
        self.document().is_some_and(EditorDocument::is_dirty)
    }
    /// Apply an edit from typing or IME input. A refused edit is already logged and shown in
    /// the editor by `try_replace`, so input handlers have nothing more to do with the error.
    pub fn replace(&mut self, range: Range<usize>, text: &str, cx: &mut Context<Self>) {
        if self.try_replace(range, text, cx).is_err() {
            tracing::debug!(target: "orin::editor", "input edit refused and reported");
        }
    }
    /// Clear the error strip after a successful edit, unless it warns that the document diverged
    /// from disk: that stays until a reload.
    pub fn settle_error(&mut self) {
        if !self.disk.diverged() {
            self.error = None;
        }
    }

    pub fn try_replace(
        &mut self,
        range: Range<usize>,
        text: &str,
        cx: &mut Context<Self>,
    ) -> Result<(), orin_editor::EditorError> {
        if self.is_masked() {
            return self
                .replace_masked(range, text, cx)
                .inspect_err(|error| self.refuse(error, cx));
        }
        if let Err(error) = self.buffer_mut().replace(range, text) {
            self.refuse(&error, cx);
            return Err(error);
        }
        self.caret_end = CaretEnd::End;
        self.wrap_side = WrapSide::RowEnd;
        self.goal = None;
        self.settle_error();
        cx.notify();
        Ok(())
    }
}

impl EventEmitter<EditorAction> for TextEditor {}

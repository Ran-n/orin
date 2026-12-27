/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 22:27:52.156156
+ Revised: 	2026/12/27 03:40:24.419641
*/

//! Find, replace and go to line in a file. Ctrl+F opens the find bar (the selected text, if one
//! line, fills it), Ctrl+H adds the replace field, Ctrl+G asks for a line. Matches are highlighted;
//! Enter / F3 go to the next, Shift+Enter / Shift+F3 to the previous, wrapping; Esc closes the bar
//! and keeps the selection on the match. The query and the case toggle are remembered.

mod bar;
mod go_to_line;
mod keys;
mod matches;

use super::{EditorAction, TextEditor};
use crate::{controls::Controls, texts::editor as texts};
use gpui::{AppContext, Context, Entity, Window};
use orin_settings::FindSettings;
use std::ops::Range;

/// What the bar asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindMode {
    Find { replace: bool },
    GoToLine,
}

impl FindMode {
    /// What the bar's first field reads until typed in.
    fn placeholder(self) -> &'static str {
        match self {
            Self::Find { .. } => texts::find(),
            Self::GoToLine => texts::line_number(),
        }
    }
}

pub struct FindState {
    pub mode: FindMode,
    pub query: Entity<TextEditor>,
    pub replacement: Entity<TextEditor>,
    pub case: bool,
    pub matches: Vec<Range<usize>>,
    /// The text's revision `matches` were found in. Offsets into any other text are meaningless,
    /// so they are found again before anything draws, steps to or replaces them.
    pub found_in: u64,
    /// The query's revision last seen, to tell typing in it from its being drawn.
    queried: u64,
    /// The match the selection is on, as an index into `matches`.
    pub current: Option<usize>,
}

impl FindState {
    /// Have each field read its placeholder in the language in use, which may have changed since the
    /// bar opened.
    fn name_fields(&self, cx: &mut Context<TextEditor>) {
        self.query
            .update(cx, |field, _| field.placeholder = self.mode.placeholder());
        self.replacement
            .update(cx, |field, _| field.placeholder = texts::replace());
    }
}

impl TextEditor {
    /// Open the bar in `mode`, with the keyboard in its first field.
    pub fn open_find(&mut self, mode: FindMode, window: &mut Window, cx: &mut Context<Self>) {
        let initial = self.find_initial(mode, window, cx);
        self.settle_line_note();
        let mut state = match self.find.take() {
            Some(state) => FindState { mode, ..state },
            None => self.new_find_state(mode, cx),
        };
        set_text(&state.query, &initial, cx);
        state.queried = state.query.update(cx, |field, _| {
            field.placeholder = mode.placeholder();
            field.buffer().revision()
        });
        window.focus(&state.query.read(cx).focus);
        self.find = Some(state);
        self.refresh_matches(cx);
        self.select_current(cx);
    }

    fn new_find_state(&self, mode: FindMode, cx: &mut Context<Self>) -> FindState {
        let controls = self.controls.clone();
        let query = find_field("find-query", mode.placeholder(), controls.clone(), cx);
        let replacement = find_field("find-replace", texts::replace(), controls, cx);
        cx.observe(&query, |view, _, cx| view.query_changed(cx))
            .detach();
        FindState {
            mode,
            query,
            replacement,
            case: self.last_find.case,
            matches: Vec::new(),
            found_in: self.buffer().revision(),
            queried: 0,
            current: None,
        }
    }

    /// The text a newly opened field starts with: one selected line, else the last query. From
    /// within the bar, what it already looks for.
    fn find_initial(&self, mode: FindMode, window: &Window, cx: &Context<Self>) -> String {
        if mode == FindMode::GoToLine {
            return String::new();
        }
        let in_bar = self.finds_text() && !self.focus.is_focused(window);
        if let Some(query) = self.query_text(cx).filter(|_| in_bar) {
            return query;
        }
        let selected = &self.buffer().text()[self.buffer().selection()];
        if !selected.is_empty() && !selected.contains('\n') {
            selected.to_owned()
        } else {
            self.last_find.query.clone()
        }
    }

    /// Whether the bar is open to find text, rather than a line.
    pub(super) fn finds_text(&self) -> bool {
        let mode = self.find.as_ref().map(|state| state.mode);
        matches!(mode, Some(FindMode::Find { .. }))
    }

    /// Take away the note that what was typed is no line number, with the line field it is about.
    fn settle_line_note(&mut self) {
        if self.find.is_some() && !self.finds_text() {
            self.settle_error();
        }
    }

    /// Close the bar and give the keyboard back, keeping the selection on the match.
    pub fn close_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settle_line_note();
        if self.find.take().is_some() {
            window.focus(&self.focus);
            cx.notify();
        }
    }

    pub(super) fn query_text(&self, cx: &Context<Self>) -> Option<String> {
        let state = self.find.as_ref()?;
        Some(state.query.read(cx).buffer().text().to_owned())
    }

    fn query_changed(&mut self, cx: &mut Context<Self>) {
        let (Some(query), Some(state)) = (self.query_text(cx), &mut self.find) else {
            return;
        };
        let revision = state.query.read(cx).buffer().revision();
        let typed = std::mem::replace(&mut state.queried, revision) != revision;
        if self.finds_text() && query != self.last_find.query {
            self.remember_find(query, cx);
            self.refresh_matches(cx);
            self.select_current(cx);
        } else if typed {
            self.settle_line_note();
            cx.notify();
        }
    }

    /// Keep the query and the case toggle, and tell the owner so it saves them.
    pub(super) fn remember_find(&mut self, query: String, cx: &mut Context<Self>) {
        let case = self
            .find
            .as_ref()
            .map_or(self.last_find.case, |state| state.case);
        self.last_find = FindSettings { query, case };
        cx.emit(EditorAction::FindChanged(self.last_find.clone()));
    }
}

/// A one-line prompt for the bar, empty and showing `placeholder` until typed in.
fn find_field(
    id: &str,
    placeholder: &'static str,
    controls: Controls,
    cx: &mut Context<TextEditor>,
) -> Entity<TextEditor> {
    cx.new(|cx| {
        let mut field = TextEditor::prompt(id, controls, cx);
        field.placeholder = placeholder;
        field
    })
}

fn set_text(field: &Entity<TextEditor>, text: &str, cx: &mut Context<TextEditor>) {
    field.update(cx, |field, cx| {
        let all = 0..field.buffer().text().len();
        field.replace(all, text, cx);
        let end = field.buffer().text().len();
        field.anchor = 0;
        field.select(0..end, cx);
    });
}

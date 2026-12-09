/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:41:45.345217
+ Revised: 	2026/12/02 16:35:32.644077
*/

//! The history menu: the open project's past sessions, newest activity first, each with its title,
//! its engine and when it was last active. Typing filters them by title; a click reopens one (or
//! selects it when it is open), and its × takes it out of the history.

use super::entry::{Entry, Item, Remove};
use crate::{agent_list::history::last_active, theme, workspace::Workspace};
use gpui::{AnyElement, App, div, prelude::*, rgb};
use orin_agents::history::{SessionRecord, seconds};
use std::time::SystemTime;

/// The search row's control id.
pub(crate) const HISTORY_SEARCH_ID: &str = "history-search";
const EMPTY: &str = "No past sessions in this project yet";
const NONE_MATCH: &str = "No past sessions match";
const SEARCH_HINT: &str = "Type to search past sessions";
/// A session the agent named nothing yet.
const UNTITLED: &str = "Untitled session";

/// Whether `record`'s title holds `query`, ignoring case; an empty query matches all.
pub(crate) fn matches(record: &SessionRecord, query: &str) -> bool {
    query.is_empty() || record.title.to_lowercase().contains(&query.to_lowercase())
}

impl Workspace {
    pub(super) fn history_entries(&self, cx: &App) -> Vec<Entry> {
        let query = self
            .menu
            .open
            .as_ref()
            .map(|open| open.query.clone())
            .unwrap_or_default();
        self.history_rows(&query, cx)
    }

    /// The search row with `query` typed in it, then the sessions it finds or the note in their
    /// place.
    fn history_rows(&self, query: &str, cx: &App) -> Vec<Entry> {
        let list = self.agent_list.read(cx);
        let all = list.past_sessions();
        let mut entries = vec![Entry::Custom(search_row(query))];
        if all.is_empty() {
            entries.push(Entry::Custom(note(EMPTY)));
            return entries;
        }
        let now = seconds(SystemTime::now());
        let shown: Vec<Entry> = all
            .iter()
            .enumerate()
            .filter(|(_, record)| matches(record, query))
            .map(|(index, record)| Entry::Item(session_item(index, record, now)))
            .collect();
        if shown.is_empty() {
            entries.push(Entry::Custom(note(NONE_MATCH)));
        }
        entries.extend(shown);
        entries
    }
}

/// One past session's row: a click reopens it, its × forgets it.
fn session_item(index: usize, record: &SessionRecord, now: u64) -> Item {
    let title = if record.title.is_empty() {
        UNTITLED.to_owned()
    } else {
        record.title.clone()
    };
    let detail = format!(
        "{} · {}",
        record.provider.models_name(),
        last_active(record.last_active, now)
    );
    let (opened, forgotten) = (record.clone(), record.clone());
    Item::new(
        format!("history-session-{index}"),
        title,
        move |view, _, cx| {
            view.agent_list
                .update(cx, |list, cx| list.reopen_past(&opened, cx))
        },
    )
    .detail(Some(detail))
    .removable(Remove {
        id: format!("history-remove-{index}"),
        tooltip: "Remove from history".into(),
        action: Box::new(move |view, _, cx| {
            let (provider, id) = (forgotten.provider, forgotten.session_id.clone());
            view.agent_list
                .update(cx, |list, cx| list.forget_past_session(provider, &id, cx));
        }),
    })
}

/// The search field: what has been typed, or how to search.
fn search_row(query: &str) -> AnyElement {
    let colors = theme::colors();
    let (text, color) = if query.is_empty() {
        (SEARCH_HINT.to_owned(), colors.muted)
    } else {
        (format!("{query}▏"), colors.text)
    };
    div()
        .id(HISTORY_SEARCH_ID)
        .mx_1()
        .mb_1()
        .px_2()
        .py_1()
        .rounded(theme::scaled(theme::RADIUS))
        .border_1()
        .border_color(rgb(colors.border))
        .bg(rgb(colors.panel))
        .text_color(rgb(color))
        .child(text)
        .into_any_element()
}

/// A muted line in place of rows.
fn note(text: &'static str) -> AnyElement {
    div()
        .px_2()
        .py_1()
        .text_color(rgb(theme::colors().muted))
        .child(text)
        .into_any_element()
}

#[cfg(test)]
mod tests;

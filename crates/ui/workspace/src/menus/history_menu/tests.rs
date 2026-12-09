/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:41:45.669278
+ Revised: 	2026/12/02 16:35:32.678170
*/

//! The history menu: its rows, newest first, typing filters them by title, and the notes for an
//! empty history and for a search that finds nothing.

use super::matches;
use crate::{
    menus::entry::Entry,
    shell_data::ShellFolder,
    workspace::{Workspace, render_tests::open},
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::{
    Provider, Reopen,
    history::{self, History, SessionRecord},
};
use orin_settings::WorkspaceSettings;
use std::path::{Path, PathBuf};

/// A record last active `after` seconds after a moment a little before now: recent enough to stay
/// in the history, which forgets sessions unused for 14 days; a larger `after` is newer.
fn record(id: &str, title: &str, after: u64) -> SessionRecord {
    let recently = history::seconds(std::time::SystemTime::now()) - 1_000;
    SessionRecord {
        provider: Provider::Claude,
        session_id: id.into(),
        title: title.into(),
        last_active: recently + after,
        reopen: Reopen::Load,
    }
}

/// A project open whose history holds `records`.
fn with_history(view: &Entity<Workspace>, records: Vec<SessionRecord>, cx: &mut VisualTestContext) {
    let root = tempfile::tempdir().unwrap();
    let mut history = History::load(root.path(), Path::new("project")).unwrap();
    for record in records {
        history.record(record);
    }
    view.update(cx, |workspace, cx| {
        workspace.agent_list.update(cx, |list, cx| {
            list.set_folder(Some(ShellFolder {
                root: PathBuf::from("project"),
                generation: 1,
            }));
            list.history_read(1, Ok(history), cx);
        })
    });
}

/// What the menu shows, typed as `query`: each row's words, or the note in their place.
fn shown(view: &Entity<Workspace>, query: &str, cx: &mut VisualTestContext) -> Vec<String> {
    view.update(cx, |workspace, cx| {
        let entries = workspace.history_rows(query, cx);
        let rows: Vec<String> = entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Item(item) => Some(item.seen().1.to_owned()),
                _ => None,
            })
            .collect();
        // The search row, then a note or the rows.
        assert!(matches!(entries[0], Entry::Custom(_)));
        if rows.is_empty() {
            vec![format!("note: {}", entries.len())]
        } else {
            rows
        }
    })
}

#[gpui::test]
fn component_rows_are_newest_first_and_typing_filters_them_by_title(cx: &mut TestAppContext) {
    let (view, cx, _folder) = open(WorkspaceSettings::default(), cx);
    with_history(
        &view,
        vec![
            record("a", "Fix the login page", 10),
            record("b", "Add dark theme", 30),
            record("c", "fix flaky TESTS", 20),
        ],
        cx,
    );
    assert_eq!(
        shown(&view, "", cx),
        ["Add dark theme", "fix flaky TESTS", "Fix the login page"]
    );
    assert_eq!(
        shown(&view, "FIX", cx),
        ["fix flaky TESTS", "Fix the login page"]
    );
    assert_eq!(shown(&view, "tests", cx), ["fix flaky TESTS"]);
    assert_eq!(
        shown(&view, "nothing like it", cx),
        ["note: 2"],
        "the search row and the note"
    );
    view.read_with(cx, |workspace, cx| {
        let entries = workspace.history_entries(cx);
        let Entry::Item(first) = &entries[1] else {
            panic!("a row")
        };
        assert_eq!(first.remove_id(), Some("history-remove-0"));
        assert!(
            first
                .detail_text()
                .is_some_and(|detail| detail.starts_with("Claude · "))
        );
    });
}

#[gpui::test]
fn component_an_empty_history_says_so(cx: &mut TestAppContext) {
    let (view, cx, _folder) = open(WorkspaceSettings::default(), cx);
    with_history(&view, Vec::new(), cx);
    assert_eq!(shown(&view, "", cx), ["note: 2"]);
}

#[test]
fn unit_a_search_matches_any_part_of_the_title_whatever_its_case() {
    let session = record("a", "Fix the Login page", 1);
    for query in ["", "fix", "LOGIN", "the login p"] {
        assert!(matches(&session, query), "{query}");
    }
    assert!(!matches(&session, "logout"));
}

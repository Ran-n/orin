/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:08:11.803964
+ Revised: 	2026/12/02 16:35:24.088845
*/

//! The session history: recording and updating, newest first, the 100 kept, pruning by age, the
//! file named by the project path's BLAKE3, and a damaged file set aside.

use super::*;
use std::time::Duration;

const DAY: u64 = 24 * 60 * 60;

fn record(id: &str, last_active: u64) -> SessionRecord {
    SessionRecord {
        provider: Provider::Claude,
        session_id: id.into(),
        title: format!("Task {id}"),
        last_active,
        reopen: Reopen::Load,
    }
}

fn ids(history: &History) -> Vec<&str> {
    history
        .sessions()
        .iter()
        .map(|record| record.session_id.as_str())
        .collect()
}

#[test]
fn unit_sessions_are_recorded_updated_and_listed_newest_first() {
    let root = tempfile::tempdir().unwrap();
    let mut history = History::load(root.path(), Path::new("/project")).unwrap();
    assert!(history.sessions().is_empty());
    history.record(record("a", 10));
    history.record(record("b", 20));
    history.record(record("c", 15));
    assert_eq!(ids(&history), ["b", "c", "a"]);
    let mut renamed = record("a", 30);
    renamed.title = "Renamed".into();
    history.record(renamed);
    assert_eq!(
        ids(&history),
        ["a", "b", "c"],
        "an update moves it up, once"
    );
    assert_eq!(history.sessions()[0].title, "Renamed");
    let mut other = record("a", 5);
    other.provider = Provider::Codex;
    history.record(other);
    assert_eq!(
        history.sessions().len(),
        4,
        "the same id of another agent is another session"
    );
}

#[test]
fn unit_the_record_round_trips_through_its_file() {
    let root = tempfile::tempdir().unwrap();
    let project = Path::new("/project");
    let mut history = History::load(root.path(), project).unwrap();
    history.record(record("a", 10));
    history.record(SessionRecord {
        reopen: Reopen::Resume,
        ..record("b", 20)
    });
    history.save().unwrap();
    let again = History::load(root.path(), project).unwrap();
    assert_eq!(again.sessions(), history.sessions());
    assert_eq!(
        again.sessions()[0].start(),
        Some(crate::Start::Resume("b".into()))
    );
    let other = History::load(root.path(), Path::new("/other")).unwrap();
    assert!(other.sessions().is_empty(), "each project has its own");
}

#[test]
fn unit_removing_forgets_one_session() {
    let root = tempfile::tempdir().unwrap();
    let mut history = History::load(root.path(), Path::new("/p")).unwrap();
    history.record(record("a", 1));
    history.record(record("b", 2));
    assert!(history.remove(Provider::Claude, "a"));
    assert!(!history.remove(Provider::Claude, "a"));
    assert!(!history.remove(Provider::Codex, "b"));
    assert_eq!(ids(&history), ["b"]);
}

#[test]
fn unit_pruning_forgets_what_wasnt_active_within_each_age() {
    let now = UNIX_EPOCH + Duration::from_secs(100 * DAY);
    for (days, kept) in [(1, 2), (2, 3), (7, 4), (14, 5)] {
        let root = tempfile::tempdir().unwrap();
        let mut history = History::load(root.path(), Path::new("/p")).unwrap();
        for (id, age) in [
            ("now", 0),
            ("hours", DAY / 2),
            ("two", 2 * DAY),
            ("week", 7 * DAY),
            ("fortnight", 14 * DAY),
        ] {
            history.record(record(id, 100 * DAY - age));
        }
        history.record(record("old", 100 * DAY - 15 * DAY));
        let pruned = history.prune(Some(Duration::from_secs(days * DAY)), now);
        assert_eq!(history.sessions().len(), kept, "{days} days");
        assert_eq!(pruned, 6 - kept);
    }
    let root = tempfile::tempdir().unwrap();
    let mut history = History::load(root.path(), Path::new("/p")).unwrap();
    history.record(record("ancient", 0));
    assert_eq!(history.prune(None, now), 0, "Never keeps them all");
    assert_eq!(history.sessions().len(), 1);
}

#[test]
fn unit_the_101st_session_drops_the_least_recently_active() {
    let root = tempfile::tempdir().unwrap();
    let mut history = History::load(root.path(), Path::new("/p")).unwrap();
    for second in 0..=MAX_RECORDS as u64 {
        history.record(record(&second.to_string(), second));
    }
    assert_eq!(history.sessions().len(), MAX_RECORDS);
    assert!(!ids(&history).contains(&"0"));
    assert_eq!(ids(&history)[0], MAX_RECORDS.to_string());
}

#[test]
fn unit_the_file_is_named_by_the_project_paths_blake3() {
    let root = Path::new("/data/sessions");
    let file = file_for(root, Path::new("/home/me/project"));
    let expected = blake3::hash(b"/home/me/project").to_hex().to_string();
    assert_eq!(file, root.join(format!("{expected}.json")));
    assert_ne!(file, file_for(root, Path::new("/home/me/other")));
}

#[test]
fn integration_a_damaged_file_is_set_aside_and_a_fresh_one_started() {
    let root = tempfile::tempdir().unwrap();
    let project = Path::new("/p");
    let path = file_for(root.path(), project);
    fs::write(&path, b"{not json").unwrap();
    let mut loaded = None;
    let logged =
        orin_process::testing::logged(|| loaded = Some(History::load(root.path(), project)));
    let mut history = loaded.unwrap().unwrap();
    assert!(history.sessions().is_empty());
    assert!(
        logged.contains("damaged session history set aside"),
        "{logged}"
    );
    let aside = path.with_extension("json.bad");
    assert_eq!(fs::read(&aside).unwrap(), b"{not json");
    history.record(record("a", 1));
    history.save().unwrap();
    assert_eq!(
        History::load(root.path(), project)
            .unwrap()
            .sessions()
            .len(),
        1
    );
}

#[test]
fn unit_the_open_sessions_round_trip_in_order_and_are_brought_back_once() {
    let root = tempfile::tempdir().unwrap();
    let project = Path::new("/p");
    let mut history = History::load(root.path(), project).unwrap();
    for (id, at) in [("a", 1), ("b", 2), ("c", 3)] {
        history.record(record(id, at));
    }
    let open = |id: &str, interrupted| OpenSession {
        provider: Provider::Claude,
        session_id: id.into(),
        interrupted,
    };
    history.set_open(OpenAtClose {
        sessions: vec![
            open("c", false),
            open("a", true),
            open("never-spoken", false),
        ],
        selected: Some(1),
    });
    history.save().unwrap();
    let mut again = History::load(root.path(), project).unwrap();
    let (back, selected) = again.take_open();
    let ids: Vec<(&str, bool)> = back
        .iter()
        .map(|(session, record)| (record.session_id.as_str(), session.interrupted))
        .collect();
    assert_eq!(
        ids,
        [("c", false), ("a", true)],
        "in order, the one never spoken to left out"
    );
    assert_eq!(selected, Some(1));
    assert_eq!(again.take_open(), (Vec::new(), None), "brought back once");
    assert_eq!(again.sessions().len(), 3, "the records stay");
}

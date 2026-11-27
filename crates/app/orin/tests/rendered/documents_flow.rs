// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:00:45.619205
//+ Revised: 	2026/11/23 16:00:45.619205
// -----------------------------------------------------------------------------

//! Documents beside their listing: opening files adds tabs in a region of their own, and neither
//! the listing nor a document ever hides the other. The edge between them, hiding each one, the
//! smallest window, closing the last tab, and the next run.

use super::{assertions::assert_screen, driver::AppDriver, layout_flow::region_width, state::*};
use anyhow::{Context, Result, ensure};
use serde_json::Value;

const LISTING: &str = "region-review";
const DOCUMENTS: &str = "region-documents";
const WIDE: u32 = 1600;
/// The smallest window Orin opens.
const NARROW: u32 = 1000;

fn selected(state: &Value, name: &str) -> bool {
    state["selected_file"]
        .as_str()
        .is_some_and(|file| file.ends_with(name))
}

/// The listing with its rows, and the document `name` in its tab, both on screen.
fn shows_listing_and(state: &Value, name: &str) -> bool {
    selected(state, name)
        && state["editor_text"].is_string()
        && [LISTING, DOCUMENTS, "file:README.md", "file:Cargo.toml"]
            .iter()
            .all(|id| has_control(state, id))
        && has_control(state, &format!("editor-tab:{name}"))
}

/// Open `name` from Files and wait for it beside the listing.
fn open(app: &mut AppDriver, name: &str) -> Result<Value> {
    app.click(&format!("file:{name}"))?;
    app.wait_for("the document beside its listing", |state| {
        shows_listing_and(state, name)
    })
}

/// The region `id`'s left edge.
fn left_edge(state: &Value, id: &str) -> Result<f64> {
    state["controls"]
        .as_array()
        .and_then(|controls| controls.iter().find(|control| control["id"] == id))
        .and_then(|control| control["x"].as_f64())
        .with_context(|| format!("{id} is not drawn"))
}

fn started() -> Result<AppDriver> {
    let mut app = AppDriver::start()?;
    app.resize(WIDE, 800)?;
    app.wait_for("listed project", |state| {
        has_control(state, "file:README.md") && has_control(state, "file:Cargo.toml")
    })?;
    Ok(app)
}

/// Each file opened from Files gets a tab in the documents region; the listing stays where it was,
/// before and after picking its tabs.
pub fn a_document_opens_in_its_own_region_and_the_listing_stays() -> Result<()> {
    let mut app = started()?;
    ensure!(!has_control(&app.state()?, DOCUMENTS), "nothing is open");
    let before = open(&mut app, "README.md")?;
    let state = open(&mut app, "Cargo.toml")?;
    ensure!(
        has_control(&state, "editor-tab:README.md"),
        "the first document keeps its tab"
    );
    for id in [LISTING, DOCUMENTS] {
        ensure!(
            left_edge(&before, id)? == left_edge(&state, id)?,
            "{id} moved when another document opened"
        );
    }
    for (tab, key) in [
        ("review-tab-changes", "changes"),
        ("review-tab-files", "files"),
    ] {
        app.click(tab)?;
        app.wait_for("the listing picked, the document kept", |state| {
            state["open_review_tab"] == key
                && selected(state, "Cargo.toml")
                && has_control(state, DOCUMENTS)
        })?;
    }
    app.click("editor-tab:README.md")?;
    app.wait_for("the first document again", |state| {
        shows_listing_and(state, "README.md")
    })?;
    app.shutdown()
}

/// The edge between them moves width from one to the other, and each hides on its own.
pub fn the_documents_resize_and_hide_apart_from_the_listing() -> Result<()> {
    let mut app = started()?;
    let before = open(&mut app, "README.md")?;
    let widths = |state: &Value| {
        Some((
            region_width(state, "review")?,
            region_width(state, "documents")?,
        ))
    };
    let (listing, documents) = widths(&before).context("both are shown")?;
    app.drag("divider-review-documents", -60.0)?;
    app.wait_for("the edge followed the pointer", |state| {
        widths(state).is_some_and(|(left, right)| {
            (left - (listing - 60.0)).abs() < 3.0 && (right - (documents + 60.0)).abs() < 3.0
        })
    })?;
    app.click("toggle-documents")?;
    app.wait_for("only the listing", |state| {
        has_control(state, LISTING) && !has_control(state, DOCUMENTS)
    })?;
    app.click("toggle-documents")?;
    app.wait_for("the document again", |state| {
        shows_listing_and(state, "README.md")
    })?;
    app.press("ctrl-alt-b")?;
    app.wait_for("only the document", |state| {
        !has_control(state, LISTING) && has_control(state, DOCUMENTS)
    })?;
    app.click("toggle-review")?;
    app.wait_for("both", |state| shows_listing_and(state, "README.md"))?;
    app.shutdown()
}

/// Closing the last document gives its room back.
pub fn closing_the_last_document_removes_its_region() -> Result<()> {
    let mut app = started()?;
    open(&mut app, "README.md")?;
    app.click("close-editor-tab:README.md")?;
    let state = app.wait_for("no documents region", |state| {
        state["selected_file"].is_null() && !has_control(state, DOCUMENTS)
    })?;
    ensure!(
        control_enabled(&state, "toggle-documents") == Some(false),
        "nothing left to show"
    );
    app.shutdown()
}

/// How a document and its listing look, at a usual size and at the smallest window, where the
/// agents step aside until they are asked for.
pub fn documents_are_drawn_beside_the_listing() -> Result<()> {
    let mut app = started()?;
    for (width, height) in [(1280, 800), (NARROW, 680)] {
        app.resize(width, height)?;
        if !has_control(&app.state()?, DOCUMENTS) {
            open(&mut app, "Cargo.toml")?;
        }
        let state = app.wait_for("both on screen", |state| {
            shows_listing_and(state, "Cargo.toml")
        })?;
        assert_screen(&mut app, &state, &format!("documents-beside-files-{width}"))?;
    }
    app.click("toggle-agents")?;
    app.wait_for("the agents asked for", |state| {
        has_control(state, "region-agents") && !has_control(state, DOCUMENTS)
    })?;
    app.click("toggle-documents")?;
    app.wait_for("the documents asked for", |state| {
        !has_control(state, "region-agents") && has_control(state, DOCUMENTS)
    })?;
    app.shutdown()
}

/// The next run keeps the documents' width; a light theme draws the same arrangement.
pub fn documents_keep_their_width_between_runs() -> Result<()> {
    let mut app = started()?;
    open(&mut app, "README.md")?;
    app.drag("divider-review-documents", -80.0)?;
    app.wait_for("documents widened", |state| {
        region_width(state, "documents").is_some_and(|width| (width - 560.0).abs() < 3.0)
    })?;
    app.shutdown()?;
    let mut saved = app.saved_settings()?;
    saved["appearance"]["theme"] = "light".into();
    let mut next = AppDriver::restart_with(&saved)?;
    next.resize(WIDE, 800)?;
    next.wait_for("listed project", |state| {
        has_control(state, "file:Cargo.toml")
    })?;
    // The next run opens a fresh copy of the project, which forgets the open file.
    open(&mut next, "Cargo.toml")?;
    let state = next.wait_for("as wide as it was left", |state| {
        region_width(state, "documents").is_some_and(|width| (width - 560.0).abs() < 3.0)
    })?;
    assert_screen(&mut next, &state, "documents-beside-files-light-1600")?;
    next.shutdown()
}

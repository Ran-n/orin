/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:50.111572
+ Revised: 	2026/12/24 13:44:44.150815
*/

//! Every control the driver reports is really drawn, whole, and not painted over.

use super::*;

pub fn assert_visible_controls(image: &RgbImage, state: &Value) -> Result<()> {
    let controls = state["controls"]
        .as_array()
        .context("state.controls must be an array")?;
    ensure!(
        !controls.is_empty(),
        "real app reported no rendered controls"
    );
    let scale = image.width() as f64
        / state["window_width"]
            .as_f64()
            .unwrap_or(image.width() as f64);
    for control in controls {
        assert_drawn_whole(image, control, scale)?;
        assert_not_cut(control)?;
    }
    assert_leaves_apart(&leaves(controls))
}

/// What lies in a strip that scrolls sideways, where one at its end is cut until it is scrolled
/// to: the prefixes of their ids.
const SCROLLING_STRIPS: [&str; 7] = [
    // The editor's and the documents region's tabs, and the × of each.
    "editor-tab",
    "close-editor-tab",
    // Conversations open as tabs in Workbench's editor, and the × of each.
    "conversation-tab-",
    "close-conversation-tab-",
    // Workbench's agent column, a tab per agent.
    "agent-tab-",
    // Mission control's tabs, All agents among them, and the × of each.
    "mission-tab-",
    "close-mission-tab-",
];

/// Whether `control` lies in a strip that scrolls sideways.
fn in_scrolling_strip(control: &Value) -> bool {
    let id = control["id"].as_str().unwrap_or_default();
    SCROLLING_STRIPS.iter().any(|strip| id.starts_with(strip))
}

/// A control's recorded area is what is left of it on screen, so only the app knows it is cut.
fn assert_not_cut(control: &Value) -> Result<()> {
    ensure!(
        control["clipped_x"] != true || in_scrolling_strip(control),
        "control is clipped: {control}"
    );
    Ok(())
}

/// A control has an area and lies inside the captured window (`scale` physical pixels per logical one).
fn assert_drawn_whole(image: &RgbImage, control: &Value, scale: f64) -> Result<()> {
    let coordinate = |name: &str| {
        control[name]
            .as_f64()
            .with_context(|| format!("invalid {name}: {control}"))
    };
    let (x, y, width, height) = (
        coordinate("x")?,
        coordinate("y")?,
        coordinate("width")?,
        coordinate("height")?,
    );
    ensure!(
        width > 0.0 && height > 0.0,
        "control has no rendered area: {control}"
    );
    ensure!(
        x >= -1.0
            && y >= -1.0
            && (x + width) * scale <= image.width() as f64 + 2.0
            && (y + height) * scale <= image.height() as f64 + 2.0,
        "control is clipped: {control}"
    );
    Ok(())
}

/// No two leaf controls are painted over each other.
fn assert_leaves_apart(leaves: &[&Value]) -> Result<()> {
    for (index, left) in leaves.iter().enumerate() {
        for right in leaves.iter().skip(index + 1) {
            ensure!(
                !overlaps(area(left), area(right)),
                "rendered controls overlap: {} and {}",
                left["id"],
                right["id"]
            );
        }
    }
    Ok(())
}

/// A control's left edge, top edge, width and height, in logical pixels.
type Area = (f64, f64, f64, f64);

fn area(control: &Value) -> Area {
    let value = |name: &str| control[name].as_f64().unwrap_or_default();
    (value("x"), value("y"), value("width"), value("height"))
}

/// Whether two areas share more than a 2px sliver both ways.
pub(super) fn overlaps(a: Area, b: Area) -> bool {
    let horizontal = (a.0 + a.2).min(b.0 + b.2) - a.0.max(b.0);
    let vertical = (a.1 + a.3).min(b.1 + b.3) - a.1.max(b.1);
    horizontal > 2.0 && vertical > 2.0
}

/// The controls that must not overlap: not containers, and not hidden under an open menu, which
/// floats over the workspace so the controls it covers are hidden, not overlapped.
fn leaves(controls: &[Value]) -> Vec<&Value> {
    let menus: Vec<Area> = controls
        .iter()
        .filter(|control| control["id"].as_str().is_some_and(is_menu))
        .map(area)
        .collect();
    controls
        .iter()
        .filter(|control| !control["id"].as_str().is_some_and(is_container))
        .filter(|control| {
            control["id"].as_str().is_some_and(in_menu)
                || !menus.iter().any(|menu| overlaps(*menu, area(control)))
        })
        .collect()
}

/// A row of the Welcome page's Recent list (`recent-0`, `recent-1`, …).
pub(super) fn is_recent_row(id: &str) -> bool {
    id.strip_prefix("recent-")
        .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit()))
}

/// An open menu, which floats over the workspace.
pub(super) fn is_menu(id: &str) -> bool {
    [
        "account-menu",
        "editor-menu",
        "project-menu",
        "new-agent-menu",
        "tab-menu",
        "file-menu",
        "history-menu",
        "agent-row-menu",
        // The message pinned above its reply floats over the rows it covers.
        "conversation-pinned-message",
    ]
    .contains(&id)
        || id.starts_with("agent-option-menu-")
        || id.starts_with("region-actions-")
}

/// Regions, session rows, the open file's tab, account cards (the Orin account's too), file rows (with their Git badge),
/// editor and conversation tabs (with their ×), recent-folder rows,
/// the Welcome page, the Markdown preview (its links), the drawer with the regions above it, and
/// open menus contain other controls by design; only leaves must not overlap.
pub(super) fn is_container(id: &str) -> bool {
    let region = id.starts_with("region-") && !id.starts_with("region-menu-");
    region
        || [
            "agent-session-",
            "project-row-",
            "project-tab-",
            // A history menu row holds its × to forget it.
            "history-session-",
            "account-card-",
            "orin-account-card",
            "file:",
            "folder:",
            "editor-tab",
            "conversation-tab-",
            "agent-tile-",
            "mission-tab-",
        ]
        .iter()
        .any(|prefix| id.starts_with(prefix))
        || [
            "welcome-page",
            "find-bar",
            "markdown-preview",
            "drawer-body",
        ]
        .contains(&id)
        || is_recent_row(id)
        || is_menu(id)
}

/// A control drawn inside an open menu, so it may lie over what the menu covers.
pub(super) fn in_menu(id: &str) -> bool {
    id.starts_with("account-menu-")
        || id == "file-mention"
        || id == "file-resolve-conflicts"
        // The history menu's search, rows and their ×, and a session row's menu.
        || id == "history-search"
        || id.starts_with("history-session-")
        || id.starts_with("history-remove-")
        || id.starts_with("agent-row-")
        || (id.starts_with("tab-") && id != "tab-menu")
        || (id.starts_with("agent-option-") && !id.starts_with("agent-option-chip-"))
        // The model menu's engine headings and the models of other engines.
        || id.starts_with("agent-model-")
}

/// How many rows' worth of pixels a drawn window differs from its corner by, at least.
const DRAWN_ROWS: usize = 12;
/// The same for a window that is mostly empty by design, such as a chat before anything is said.
pub const SPARSE_ROWS: usize = 4;

pub fn assert_real_pixels(image: &RgbImage) -> Result<()> {
    assert_drawn_rows(image, DRAWN_ROWS)
}

/// The capture is really drawn: at least `rows` rows' worth of its pixels differ from its corner.
pub fn assert_drawn_rows(image: &RgbImage, rows: usize) -> Result<()> {
    let first = image.get_pixel(0, 0);
    let varying = image
        .pixels()
        .filter(|pixel| {
            pixel
                .0
                .iter()
                .zip(first.0)
                .any(|(left, right)| left.abs_diff(right) > 12)
        })
        .count();
    if varying <= image.width() as usize * rows {
        // Keep what was captured, so a blank window can be told from one drawn wrong.
        let artifacts = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/rendered/artifacts")
            .join(crate::rendered::snapshots::TARGET);
        std::fs::create_dir_all(&artifacts)?;
        let saved = artifacts.join("blank-capture.png");
        image.save(&saved)?;
        anyhow::bail!(
            "the window gave a blank or mostly blank capture (saved as {})",
            saved.display()
        );
    }
    Ok(())
}

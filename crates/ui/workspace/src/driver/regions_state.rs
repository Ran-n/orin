// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:18.591563
//+ Revised: 	2026/11/23 16:00:48.830773
// -----------------------------------------------------------------------------

//! The layout as the test driver reads it: the saved regions and where each is drawn.

use crate::{regions::page_width, shared::SharedAccess, workspace::Workspace};
use gpui::{App, Window};
use orin_settings::{Layout, RegionId};
use serde_json::{Map, Value, json};

impl Workspace {
    /// Where every region is, as saved and as drawn this frame.
    pub(super) fn regions_state(&self, window: &Window, cx: &App) -> Value {
        let layout = &self.settings(cx).layout;
        let shown: Vec<Value> = self
            .region_spans(page_width(window), cx)
            .iter()
            .map(|span| json!({"id": span.id.key(), "left": span.left, "width": span.width}))
            .collect();
        let mut state = placement_state(layout, shown);
        state.extend(workbench_state(layout));
        Value::Object(state)
    }
}

/// Where the regions sit in the arrangement, and which of them are drawn.
fn placement_state(layout: &Layout, shown: Vec<Value>) -> Map<String, Value> {
    let arrangement = layout.arrangement();
    let order: Vec<&str> = arrangement.order().iter().map(|id| id.key()).collect();
    fields([
        ("kind", json!(layout.kind.key())),
        ("order", json!(order)),
        ("regions", Value::Object(region_widths(layout))),
        ("shown", Value::Array(shown)),
        ("terminal_dock", json!(arrangement.terminal_dock().key())),
        ("terminal_open", json!(layout.terminal_open)),
        ("terminal_height", json!(layout.terminal_height)),
        ("showing_agent", json!(layout.mission.showing_agent)),
    ])
}

/// Each region's saved width and whether it is visible, keyed by region.
fn region_widths(layout: &Layout) -> Map<String, Value> {
    let arrangement = layout.arrangement();
    RegionId::ALL
        .into_iter()
        .filter_map(|id| {
            let region = arrangement.region(id)?;
            Some((
                id.key().to_owned(),
                json!({"width": region.width, "visible": region.visible}),
            ))
        })
        .collect()
}

/// The workbench's sidebar and editor groups, and the review pane.
fn workbench_state(layout: &Layout) -> Map<String, Value> {
    let workbench = &layout.workbench;
    let groups = &workbench.groups;
    let split = groups
        .split
        .map(|split| format!("{split:?}").to_lowercase());
    let tabs: Vec<usize> = groups.tabs.iter().map(Vec::len).collect();
    let pane = layout.review_pane().copied().unwrap_or_default();
    fields([
        ("sidebar_view", json!(workbench.view.key())),
        ("agents_as", json!(workbench.agents_as.key())),
        ("editor_split", json!(split)),
        ("editor_tabs", json!(tabs)),
        ("review_wide", json!(pane.review_wide)),
        ("review_tab", json!(pane.review_tab.key())),
    ])
}

fn fields<const N: usize>(pairs: [(&str, Value); N]) -> Map<String, Value> {
    pairs
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect()
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:47.749965
//+ Revised: 	2026/11/26 10:09:44.835346
// -----------------------------------------------------------------------------

//! A stand-in for the folder picker and the file manager, for tests of what asks for them.
//!
//! Doesn't own: anything outside tests; without [`install`] the system's own are used.

use super::Picked;
use gpui::{App, Global};
use std::{
    cell::Cell,
    path::{Path, PathBuf},
};

/// What the picker answers, and what the file manager was asked to show.
struct StandIn {
    picked: Picked,
    shown: Vec<PathBuf>,
    /// How many pickers were asked for.
    asked: Cell<usize>,
}

impl Global for StandIn {}

/// Answer every later picker with `picked`, and keep what is to be shown from opening anything.
pub fn install(picked: Picked, cx: &mut App) {
    cx.set_global(StandIn {
        picked,
        shown: Vec::new(),
        asked: Cell::new(0),
    });
}

/// What the file manager was asked to show since [`install`].
pub fn all_shown(cx: &App) -> Vec<PathBuf> {
    cx.try_global::<StandIn>()
        .map(|stand_in| stand_in.shown.clone())
        .unwrap_or_default()
}

/// How many pickers were asked for since [`install`].
pub fn times_asked(cx: &App) -> usize {
    cx.try_global::<StandIn>()
        .map_or(0, |stand_in| stand_in.asked.get())
}

pub(super) fn picked(cx: &App) -> Option<Picked> {
    cx.try_global::<StandIn>().map(|stand_in| {
        stand_in.asked.set(stand_in.asked.get() + 1);
        stand_in.picked.clone()
    })
}

/// Whether a stand-in took `path` in place of the file manager.
pub(super) fn shown(path: &Path, cx: &mut App) -> bool {
    if !cx.has_global::<StandIn>() {
        return false;
    }
    cx.global_mut::<StandIn>().shown.push(path.to_path_buf());
    true
}

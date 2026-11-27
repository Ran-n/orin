// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 17:28:12.009808
//+ Revised: 	2026/11/18 12:58:00.839273
// -----------------------------------------------------------------------------

//! The grid of tiles in All agents: how many columns fit, and how long a turn has run.

use std::time::Duration;

/// The narrowest a tile gets before the grid drops a column.
const TILE_MIN_WIDTH: f32 = 320.0;
const MAX_COLUMNS: usize = 4;

/// Columns for a grid `width` logical pixels wide: one per 320 px, from 1 to 4.
pub fn grid_columns(width: f32) -> usize {
    ((width / TILE_MIN_WIDTH).floor() as usize).clamp(1, MAX_COLUMNS)
}

/// A turn's length as a tile shows it: "8s", "2m 05s", "1h 03m".
pub fn elapsed_label(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs();
    match (seconds / 3600, seconds / 60 % 60, seconds % 60) {
        (0, 0, seconds) => format!("{seconds}s"),
        (0, minutes, seconds) => format!("{minutes}m {seconds:02}s"),
        (hours, minutes, _) => format!("{hours}h {minutes:02}m"),
    }
}

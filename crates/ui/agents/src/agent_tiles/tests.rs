// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 17:28:12.384030
//+ Revised: 	2026/11/18 12:58:07.349375
// -----------------------------------------------------------------------------

//! The grid's column count and how a turn's time reads.

use super::{elapsed_label, grid::grid_columns};
use std::time::Duration;

#[test]
fn unit_one_column_per_320_px_from_one_to_four() {
    assert_eq!(grid_columns(0.), 1);
    assert_eq!(grid_columns(319.), 1);
    assert_eq!(grid_columns(640.), 2);
    assert_eq!(grid_columns(1000.), 3);
    assert_eq!(grid_columns(1440.), 4);
    assert_eq!(grid_columns(4000.), 4);
}

#[test]
fn unit_turn_time_reads_in_seconds_minutes_or_hours() {
    let after = Duration::from_secs;
    assert_eq!(elapsed_label(after(0)), "0s");
    assert_eq!(elapsed_label(after(59)), "59s");
    assert_eq!(elapsed_label(after(125)), "2m 05s");
    assert_eq!(elapsed_label(after(3_780)), "1h 03m");
}

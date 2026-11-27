// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:45.803751
//+ Revised: 	2026/11/27 02:04:48.144663
// -----------------------------------------------------------------------------

//! Design sizes in logical pixels at the default text size; draw them through `scaled`.

pub const TEXT_SIZE: f32 = 13.0;
pub const SMALL_TEXT: f32 = 12.0;
pub const TINY_TEXT: f32 = 11.0;
pub const HEADING_TEXT: f32 = 18.0;
pub const TITLE_BAR_HEIGHT: f32 = 34.0;
pub const HEADER_HEIGHT: f32 = 32.0;
pub const STATUS_BAR_HEIGHT: f32 = 22.0;
pub const CONTROL_HEIGHT: f32 = 24.0;
pub const ICON_SIZE: f32 = 14.0;
pub const ROW_HEIGHT: f32 = 22.0;
pub const RADIUS: f32 = 4.0;
/// How much of an unavailable box shows: its content stays readable, plainly dimmed.
pub const DISABLED_OPACITY: f32 = 0.55;
/// GPUI's spacing helpers (`p_2`, `gap_1`, …) are in rems of this size.
pub const REM: f32 = 16.0;

// Code and terminal geometry.
pub const CODE_TEXT: f32 = 13.0;
pub const CODE_LINE: f32 = 19.0;
pub const CODE_PADDING: f32 = 12.0;
pub const GUTTER: f32 = 52.0;
pub const LINE_NUMBER_TEXT: f32 = 12.0;
pub const CARET_HEIGHT: f32 = 18.0;
pub const TERMINAL_LINE: f32 = 18.0;
pub const TERMINAL_CELL: f32 = 7.8;

/// Divider hit area between regions; layout geometry, not scaled with text.
pub const DIVIDER_WIDTH: f32 = 5.0;

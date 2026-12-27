/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 17:55:47.419837
+ Revised: 	2026/12/27 03:40:27.037173
*/

//! The parts of Orin's interface every component shares: the theme, controls, icons and assets, the
//! account's avatar,
//! file icons, the folder picker, motion, the settings store each component reads and edits, the wording of project
//! errors, the background messages, and the window's actions. Components depend on this crate and
//! never on each other (ADR-010).

pub mod actions;
pub mod assets;
pub mod avatar;
pub mod controls;
pub mod diff_view;
mod drawn_scale;
pub mod editor;
pub mod events;
pub mod file_icons;
pub mod folders;
pub mod highlight;
pub mod keymap;
mod long_line;
pub mod markdown_view;
pub mod mascot_frame;
pub mod motion;
pub mod project_errors;
pub mod project_model;
pub mod sentence;
pub mod shared;
pub mod shell_data;
mod texts;
pub mod theme;
pub mod widgets;

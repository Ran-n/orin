/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 00:33:48.140675
+ Revised: 	2026/12/27 03:40:24.183173
*/

//! The open file as a component of Orin's window: the code view (the file, its diffs and its
//! Markdown preview) and how it is laid out.

// The shared base, named from the crate root as the components named it from `desktop`.
pub(crate) use orin_ui_shared::{
    assets, controls, diff_view, editor, events, markdown_view, project_errors, project_model,
    sentence, shared, theme, widgets,
};

pub mod code_layout;
pub mod code_view;
mod texts;

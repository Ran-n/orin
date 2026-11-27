// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 22:43:37.001063
//+ Revised: 	2026/11/18 20:22:36.120732
// -----------------------------------------------------------------------------

//! File-type and folder-role icons for the Files column and the Code header.
//!
//! Every glyph is a monochrome Lucide icon tinted with an existing palette colour, so the four
//! themes stay coherent with their code colours. Rules are data tables: one place to add a type.

mod file_rules;
mod files;
mod folders;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub use files::FileKind;
pub use files::file_icon;
pub use folders::{FolderKind, FolderState, folder_icon, folder_kind_for};

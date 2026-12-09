// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:50.919846
//+ Revised: 	2026/11/30 05:41:50.919846
// -----------------------------------------------------------------------------

//! The `@` mention menu, directly above the message box like the command menu: one row per
//! matching file or folder (its icon, its name, then its folder in `muted`), or what is happening
//! while the files are read, or why they couldn't be.

use super::command_menu::{menu_frame, note_row};
use crate::{
    agent_view::{AgentView, mention_menu::MentionRows},
    controls::{ControlSpec, Emphasis, icon},
    file_icons::{FolderState, file_icon, folder_icon},
    theme,
};
use gpui::{AnyElement, Context, div, prelude::*, rgb};
use orin_project::{MAX_MENTIONABLE, Mentionable};

const FINDING: &str = "Finding files…";
const NOTHING: &str = "No file or folder matches";

impl AgentView {
    /// The open mention menu; `None` while it is closed.
    pub(super) fn mention_menu_list(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let colors = theme::colors();
        let shown: Vec<AnyElement> = match self.mention_rows(cx)? {
            MentionRows::Finding => vec![note(FINDING.into(), colors.muted)],
            MentionRows::Failed(error) => vec![note(error.to_owned(), colors.error)],
            MentionRows::Found { list, rows } => self.found_rows(list, &rows, cx),
        };
        let menu = menu_frame("mention-menu")
            .track_scroll(&self.mentions.scroll)
            .children(shown);
        Some(menu.into_any_element())
    }

    /// The matching paths, best first, then a note when the list was cut.
    fn found_rows(
        &self,
        list: &Mentionable,
        rows: &[usize],
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let paths: Vec<String> = rows
            .iter()
            .map(|&index| list.paths[index].clone())
            .collect();
        let highlighted = self.highlighted_mention(&paths);
        let mut shown: Vec<AnyElement> = paths
            .iter()
            .enumerate()
            .map(|(row, path)| {
                let emphasis = if row == highlighted {
                    Emphasis::Selected
                } else {
                    Emphasis::Normal
                };
                let shown = Row {
                    index: row,
                    path,
                    emphasis,
                };
                self.mention_row(shown, cx)
            })
            .collect();
        if shown.is_empty() {
            shown.push(note(NOTHING.into(), theme::colors().muted));
        }
        if list.cut {
            let cut = format!(
                "Only the first {} files are listed",
                thousands(MAX_MENTIONABLE)
            );
            shown.push(note(cut, theme::colors().muted));
        }
        shown
    }

    /// One path: a click or Enter on it (once reached with Tab) picks it.
    fn mention_row(&self, row: Row, cx: &Context<Self>) -> AnyElement {
        let picked = row.path.to_owned();
        ControlSpec::new(format!("agent-mention-{}", row.index), &self.controls, cx)
            .full_width()
            .emphasis(row.emphasis)
            .element(row_content(row.path), move |view, window, cx| {
                view.pick_mention(&picked, window, cx)
            })
    }
}

/// One row of the menu: its place, its path, and whether it is highlighted.
struct Row<'a> {
    index: usize,
    path: &'a str,
    emphasis: Emphasis,
}

fn note(text: String, color: u32) -> AnyElement {
    note_row(text, color).into_any_element()
}

/// The icon the file tree shows for it, its name, then the folder it is in.
fn row_content(path: &str) -> AnyElement {
    let colors = theme::colors();
    let (name, folder) = split(path);
    let (glyph, color) = if path.ends_with('/') {
        folder_icon(name, FolderState::Closed)
    } else {
        file_icon(name)
    };
    let shown_name = if path.ends_with('/') {
        format!("{name}/")
    } else {
        name.to_owned()
    };
    let folder = div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_color(rgb(colors.muted))
        .child(folder.to_owned());
    theme::row()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .gap_2()
        .px_2()
        .child(icon(glyph, color))
        .child(
            div()
                .flex_shrink_0()
                .text_color(rgb(colors.text))
                .child(shown_name),
        )
        .child(folder)
        .into_any_element()
}

/// A path's name and the folder it is in (`src/ui/` for `src/ui/view.rs`); a folder's name
/// without its `/`.
fn split(path: &str) -> (&str, &str) {
    let trimmed = path.strip_suffix('/').unwrap_or(path);
    match trimmed.rfind('/') {
        Some(at) => (&trimmed[at + 1..], &trimmed[..=at]),
        None => (trimmed, ""),
    }
}

/// 50000 as "50,000".
fn thousands(count: usize) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{split, thousands};

    #[test]
    fn unit_a_path_splits_into_its_name_and_folder() {
        assert_eq!(split("src/ui/view.rs"), ("view.rs", "src/ui/"));
        assert_eq!(split("src/ui/"), ("ui", "src/"));
        assert_eq!(split("README.md"), ("README.md", ""));
        assert_eq!(thousands(50_000), "50,000");
        assert_eq!(thousands(999), "999");
    }
}

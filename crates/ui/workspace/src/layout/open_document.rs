//! The document the next agent message names: the file open in the editor group last used, and
//! the lines selected in it, kept on the agent list as the editor changes.
//!
//! Doesn't own: what goes with the message (`orin_ui_agents::agent_view::context`) or the chip.

use crate::{shared::SharedAccess, shell_data::OpenDocument, workspace::Workspace};
use gpui::{App, Context};
use orin_agents::mentions::MAX_SELECTION_BYTES;
use orin_settings::ViewerMode;
use std::{ops::Range, path::PathBuf};

impl Workspace {
    /// The file the editor group last used shows in its editor, with its selection. A diff, a
    /// file still loading, and one that can't be edited (binary, unreadable) name none.
    pub(crate) fn open_document(&self, cx: &App) -> Option<OpenDocument> {
        let group = self.active_group(cx);
        let settings = self.settings(cx);
        let path = settings.document_file(group)?;
        if settings.document_mode(group) != ViewerMode::File {
            return None;
        }
        let code = self.code_view_for(group).read(cx);
        let shown = code.showing.shown.as_ref().map(|(shown, _)| shown);
        if shown != Some(path) {
            return None;
        }
        let buffer = code.editor.as_ref()?.read(cx).buffer();
        Some(document_of(path.clone(), buffer.text(), buffer.selection()))
    }

    /// Tell the agent list which document the next message names, when that changed.
    pub(crate) fn sync_open_document(&mut self, cx: &mut Context<Self>) {
        let document = self.open_document(cx);
        self.agent_list
            .update(cx, |list, cx| list.set_open_document(document, cx));
    }
}

/// `path` with the lines `selection` covers in `text`, counted from 1. A selection that ends at a
/// line's start leaves that line out, as a selection of whole lines does.
pub(crate) fn document_of(path: PathBuf, text: &str, selection: Range<usize>) -> OpenDocument {
    if selection.is_empty() {
        return OpenDocument {
            path,
            lines: None,
            selected: None,
        };
    }
    let first = line_at(text, selection.start);
    let ends_a_line = text[..selection.end].ends_with('\n');
    let last_byte = if ends_a_line {
        selection.end - 1
    } else {
        selection.end
    };
    let last = line_at(text, last_byte).max(first);
    let selected = text[selection.clone()].to_owned();
    OpenDocument {
        path,
        lines: Some((first, last)),
        selected: (selected.len() <= MAX_SELECTION_BYTES).then_some(selected),
    }
}

/// The line, from 1, that byte `offset` of `text` is on.
fn line_at(text: &str, offset: usize) -> usize {
    1 + text.as_bytes()[..offset]
        .iter()
        .filter(|&&byte| byte == b'\n')
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "one\ntwo\nthree\nfour\n";

    #[test]
    fn unit_no_selection_names_the_file_alone() {
        let document = document_of(PathBuf::from("a.rs"), TEXT, 5..5);
        assert_eq!((document.lines, document.selected), (None, None));
    }

    #[test]
    fn unit_a_selection_names_its_lines_and_text() {
        let document = document_of(PathBuf::from("a.rs"), TEXT, 4..10);
        assert_eq!(document.lines, Some((2, 3)));
        assert_eq!(document.selected.as_deref(), Some("two\nth"));
        let whole_lines = document_of(PathBuf::from("a.rs"), TEXT, 4..14);
        assert_eq!(
            whole_lines.lines,
            Some((2, 3)),
            "the line after isn't counted"
        );
        let one = document_of(PathBuf::from("a.rs"), TEXT, 0..4);
        assert_eq!(one.lines, Some((1, 1)));
    }

    #[test]
    fn unit_a_selection_over_the_limit_keeps_its_lines_but_not_its_text() {
        let long = "x\n".repeat(MAX_SELECTION_BYTES);
        let document = document_of(PathBuf::from("a.rs"), &long, 0..long.len());
        assert_eq!(document.lines, Some((1, MAX_SELECTION_BYTES)));
        assert_eq!(document.selected, None);
    }
}

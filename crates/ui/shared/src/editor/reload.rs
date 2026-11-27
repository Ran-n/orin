// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 04:28:07.807417
//+ Revised: 	2026/11/25 19:51:06.676155
// -----------------------------------------------------------------------------

//! Taking the open file's text from disk, over unsaved edits too: what differs replaces the
//! buffer's as one undoable edit and the disk copy becomes the saved one, so Ctrl+Z brings the
//! edits back.

use crate::long_line::char_floor;
use orin_editor::{EditorDocument, EditorError, TextEdit};
use orin_project::FileContent;
use std::ops::Range;

/// Replace `document`'s text with `file`'s as one undo step, then take `file` as saved. Nothing
/// changes when the text is refused, so the edits stay in place.
pub fn adopt_disk(document: &mut EditorDocument, file: FileContent) -> Result<(), EditorError> {
    let buffer = document.buffer_mut();
    let edit = change(buffer.text(), &file.text, &buffer.selection());
    buffer.apply(&edit)?;
    document.accept_saved(file)
}

/// The edit that turns `old` into `new`: it leaves alone what both start and end with, and the
/// selection of text there stays on it.
fn change(old: &str, new: &str, selection: &Range<usize>) -> TextEdit {
    let start = common_start(old, new);
    let kept = common_end(&old[start..], &new[start..]);
    let (old_end, new_end) = (old.len() - kept, new.len() - kept);
    let moved = |offset: usize| {
        if offset <= start {
            offset
        } else if offset >= old_end {
            offset - old_end + new_end
        } else {
            char_floor(new, offset.min(new_end))
        }
    };
    let selection = moved(selection.start)..moved(selection.end);
    TextEdit::new(start..old_end, &new[start..new_end], selection)
}

/// How many bytes `old` and `new` start with alike, in whole characters.
fn common_start(old: &str, new: &str) -> usize {
    let alike = old.chars().zip(new.chars()).take_while(|(a, b)| a == b);
    alike.map(|(character, _)| character.len_utf8()).sum()
}

/// How many bytes `old` and `new` end with alike, in whole characters.
fn common_end(old: &str, new: &str) -> usize {
    let alike = old.chars().rev().zip(new.chars().rev());
    let alike = alike.take_while(|(a, b)| a == b);
    alike.map(|(character, _)| character.len_utf8()).sum()
}

#[cfg(test)]
mod tests {
    use super::{adopt_disk, change};
    use orin_editor::EditorDocument;
    use orin_project::{FileContent, Project};
    use std::fs;
    use tempfile::TempDir;

    fn read(directory: &TempDir, text: &str) -> FileContent {
        fs::write(directory.path().join("file.txt"), text).unwrap();
        let project = Project::open(directory.path()).unwrap();
        project.read_file(std::path::Path::new("file.txt")).unwrap()
    }

    #[test]
    fn unit_a_reload_takes_the_disk_text_and_is_not_dirty() {
        let directory = TempDir::new().unwrap();
        let mut document = EditorDocument::from_file(read(&directory, "saved"));
        document.buffer_mut().replace(0..5, "unsaved").unwrap();
        let disk = read(&directory, "from disk");
        adopt_disk(&mut document, disk).unwrap();
        assert_eq!(document.buffer().text(), "from disk");
        assert!(!document.is_dirty());
    }

    #[test]
    fn regression_undo_after_a_reload_brings_the_unsaved_text_back() {
        let directory = TempDir::new().unwrap();
        let mut document = EditorDocument::from_file(read(&directory, "saved"));
        document.buffer_mut().replace(0..5, "unsaved").unwrap();
        adopt_disk(&mut document, read(&directory, "from disk")).unwrap();
        assert!(document.buffer_mut().undo());
        assert_eq!(document.buffer().text(), "unsaved");
        assert!(document.is_dirty());
    }

    #[test]
    fn unit_only_what_differs_is_replaced_and_the_selection_moves_around_it() {
        let edit = change("one two three", "one 2 and three", &(8..13));
        assert_eq!((edit.range, edit.text.as_str()), (4..7, "2 and"));
        assert_eq!(edit.selection, 10..15, "after it");
        assert_eq!(change("ab", "axb", &(0..1)).selection, 0..1, "before it");
        assert_eq!(change("same", "same", &(1..3)).selection, 1..3);
        assert_eq!(change("long text", "", &(2..9)).selection, 0..0);
    }

    proptest::proptest! {
        #[test]
        fn property_any_change_gives_the_new_text_and_a_selection_in_it(
            old in "[aé\r\n🌱]{0,12}", new in "[aé\r\n🌱]{0,12}", from in 0usize..40, to in 0usize..40,
        ) {
            let floor = |offset| crate::long_line::char_floor(&old, offset);
            let selection = floor(from.min(to))..floor(from.max(to));
            let edit = change(&old, &new, &selection);
            proptest::prop_assert_eq!(edit.applied_to(&old), new.clone());
            proptest::prop_assert!(edit.selection.start <= edit.selection.end);
            proptest::prop_assert!(new.is_char_boundary(edit.selection.start));
            proptest::prop_assert!(new.is_char_boundary(edit.selection.end));
        }
    }
}

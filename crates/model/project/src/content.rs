// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 14:07:31.282048
//+ Revised: 	2026/11/25 21:05:27.474243
// -----------------------------------------------------------------------------

//! A text file's content: its text, the byte order mark in front of it, and its bytes on disk.
//!
//! Doesn't own: reading a file (`files.rs`) or writing one (`saving.rs`).

use super::{FileVersion, ProjectError};
use std::path::PathBuf;

/// The longest file Orin opens or saves, its byte order mark included.
pub const MAX_FILE_BYTES: usize = 1024 * 1024;

/// Whether a file starts with a UTF-8 byte order mark. It isn't part of the text, where it would
/// be a character the developer can't see and text could be typed in front of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteOrderMark {
    Absent,
    Present,
}

impl ByteOrderMark {
    /// What the file starts with, before its text.
    pub(crate) fn bytes(self) -> &'static [u8] {
        match self {
            Self::Absent => b"",
            Self::Present => b"\xef\xbb\xbf",
        }
    }
}

/// A text file as it was read or saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileContent {
    pub relative_path: PathBuf,
    /// The text, without the byte order mark.
    pub text: String,
    pub mark: ByteOrderMark,
    /// How long the file is on disk, its byte order mark included.
    pub byte_len: usize,
    pub version: FileVersion,
}

impl FileContent {
    /// Whether both are the same file in the same state, byte for byte. A text typed with a mark
    /// in front is read back without it, so the texts alone may differ.
    pub fn is_same_as(&self, other: &Self) -> bool {
        self.version.matches(&other.version) && self.bytes() == other.bytes()
    }

    /// Whether both are the same file with the same bytes, whenever it was written.
    pub fn holds_same_as(&self, other: &Self) -> bool {
        self.version.is_of_same_file(&other.version) && self.bytes() == other.bytes()
    }

    /// What the file holds on disk.
    pub(crate) fn bytes(&self) -> Vec<u8> {
        encode(self.mark, &self.text)
    }
}

/// The bytes of a file that holds `text` behind `mark`.
pub(crate) fn encode(mark: ByteOrderMark, text: &str) -> Vec<u8> {
    [mark.bytes(), text.as_bytes()].concat()
}

/// The text in a file's bytes, and whether a byte order mark is in front of it.
pub(crate) fn decode(bytes: Vec<u8>) -> Result<(String, ByteOrderMark), ProjectError> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(ProjectError::TooLarge);
    }
    if bytes.contains(&0) {
        return Err(ProjectError::Binary);
    }
    let mut text = String::from_utf8(bytes).map_err(|_| ProjectError::Encoding)?;
    if text.starts_with('\u{feff}') {
        text.remove(0);
        return Ok((text, ByteOrderMark::Present));
    }
    Ok((text, ByteOrderMark::Absent))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_empty_text() {
        let empty = (String::new(), ByteOrderMark::Absent);
        assert_eq!(decode(Vec::new()).unwrap(), empty);
    }

    #[test]
    fn unit_only_the_first_mark_is_taken_from_the_text() {
        let bytes = "\u{feff}\u{feff}a".as_bytes().to_vec();
        let (text, mark) = decode(bytes.clone()).unwrap();
        assert_eq!((text.as_str(), mark), ("\u{feff}a", ByteOrderMark::Present));
        assert_eq!(encode(mark, &text), bytes);
    }

    #[test]
    fn gives_size_limit_precedence_over_binary_detection() {
        assert!(matches!(
            decode(vec![0; MAX_FILE_BYTES + 1]),
            Err(ProjectError::TooLarge)
        ));
    }

    #[test]
    fn distinguishes_binary_from_invalid_encoding() {
        assert!(matches!(decode(vec![0]), Err(ProjectError::Binary)));
        assert!(matches!(decode(vec![255]), Err(ProjectError::Encoding)));
    }
}

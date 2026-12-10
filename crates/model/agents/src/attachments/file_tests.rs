/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:43.287068
+ Revised: 	2026/12/10 00:31:43.287068
*/

//! Images read from files and moved into them: what a failed read or write reports, and what
//! survives it.

use super::*;
use std::path::Path;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n rest";

fn image() -> ImageAttachment {
    ImageAttachment::new("shot.png", PNG.to_vec()).expect("a PNG within limits")
}

#[test]
fn unit_an_attachment_debug_text_names_it_without_its_bytes() {
    let debug = format!("{:?}", image());
    assert!(debug.contains("name: \"shot.png\""), "{debug}");
    assert!(debug.contains("mime: \"image/png\""), "{debug}");
    assert!(debug.contains(&format!("size: {}", PNG.len())), "{debug}");
    assert!(!debug.contains("data"), "{debug}");
}

#[test]
fn unit_an_image_that_cannot_be_read_is_named_with_the_reason() {
    let temp = tempfile::tempdir().unwrap();
    let refused = ImageAttachment::read(&temp.path().join("gone.png"));
    assert!(
        matches!(&refused, Err(AttachError::Unreadable(name, _)) if name == "gone.png"),
        "{refused:?}"
    );
    // A path with no file name (a folder's `..`) is named by the path itself.
    let refused = ImageAttachment::read(Path::new(".."));
    assert!(
        matches!(&refused, Err(AttachError::Unreadable(name, _)) if name == ".."),
        "{refused:?}"
    );
}

#[test]
fn unit_a_file_over_5_mb_is_refused_before_it_is_read() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("huge.png");
    let file = std::fs::File::create(&path).unwrap();
    file.set_len(MAX_IMAGE_BYTES as u64 + 1).unwrap();
    assert_eq!(ImageAttachment::read(&path), Err(AttachError::TooBig));
}

#[test]
fn regression_a_failed_spill_keeps_the_image_in_memory() {
    // The partial file's name is taken by a folder, so the write fails and cannot be cleaned up.
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("1.part")).unwrap();
    let file = temp.path().join("1.png");
    let mut image = image();
    let bytes = image.data.clone();
    assert!(image.spill(&file).is_err());
    assert_eq!(image.data, bytes, "the bytes stay");
    assert_eq!(image.stored, None);
    assert!(!file.exists());
}

#[test]
fn unit_a_spilled_image_is_stored_once_and_its_bytes_are_gone() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("1.png");
    let mut image = image();
    image.spill(&file).unwrap();
    assert_eq!(image.stored.as_deref(), Some(file.as_path()));
    assert!(image.data.is_empty());
    assert!(image.spill(&temp.path().join("2.png")).is_ok());
    assert!(!temp.path().join("2.png").exists(), "not written twice");
}

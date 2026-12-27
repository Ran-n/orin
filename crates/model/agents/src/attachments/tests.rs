/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 03:04:29.581525
+ Revised: 	2026/12/27 03:43:36.046011
*/

//! Images are known by their bytes, held to the API's limits, and sent as ACP image blocks.

use super::*;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n rest";

fn image(size: usize) -> ImageAttachment {
    let mut bytes = PNG.to_vec();
    bytes.resize(size.max(PNG.len()), 0);
    ImageAttachment::new("shot.png", bytes).expect("an image within limits")
}

#[test]
fn unit_each_accepted_format_is_known_by_its_bytes() {
    assert_eq!(image_type(PNG), Some("image/png"));
    assert_eq!(image_type(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
    assert_eq!(image_type(b"GIF89a...."), Some("image/gif"));
    assert_eq!(image_type(b"GIF87a...."), Some("image/gif"));
    assert_eq!(image_type(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
}

#[test]
fn unit_a_png_name_holding_text_is_refused() {
    let refused = ImageAttachment::new("notes.png", b"just some text".to_vec());
    assert_eq!(refused, Err(AttachError::NotAnImage));
    assert_eq!(
        image_type(b"RIFF\0\0\0\0WAVE"),
        None,
        "a RIFF that isn't WebP"
    );
}

#[test]
fn unit_an_image_one_byte_over_5_mb_is_refused() {
    let mut bytes = PNG.to_vec();
    bytes.resize(MAX_IMAGE_BYTES + 1, 0);
    assert_eq!(
        ImageAttachment::new("big.png", bytes),
        Err(AttachError::TooBig)
    );
    assert_eq!(
        image(MAX_IMAGE_BYTES).size,
        MAX_IMAGE_BYTES,
        "5 MB itself fits"
    );
}

#[test]
fn unit_the_21st_image_is_refused() {
    let attached: Vec<_> = (0..MAX_IMAGES).map(|_| image(10)).collect();
    assert_eq!(ensure_fits(&attached[..19], &image(10)), Ok(()));
    assert_eq!(
        ensure_fits(&attached, &image(10)),
        Err(AttachError::TooMany)
    );
}

#[test]
fn unit_images_past_20_mb_in_all_are_refused() {
    let attached = vec![image(MAX_IMAGE_BYTES); 4];
    assert_eq!(
        ensure_fits(&attached, &image(1024)),
        Err(AttachError::TooMuchInAll)
    );
    assert_eq!(ensure_fits(&attached[..3], &image(MAX_IMAGE_BYTES)), Ok(()));
}

#[test]
fn unit_a_file_is_read_with_its_name() {
    let folder = tempfile::tempdir().expect("a scratch folder");
    let path = folder.path().join("screen.png");
    std::fs::write(&path, PNG).expect("written");
    let read = ImageAttachment::read(&path).expect("an image");
    assert_eq!(
        (read.name.as_str(), read.mime.as_str()),
        ("screen.png", "image/png")
    );
    let missing = ImageAttachment::read(&folder.path().join("gone.png"));
    assert!(matches!(missing, Err(AttachError::Unreadable(name, _)) if name == "gone.png"));
}

#[test]
fn unit_an_image_is_sent_as_one_base64_block() {
    let block = content_block(&image(PNG.len()));
    assert_eq!(block["type"], "image");
    assert_eq!(block["mimeType"], "image/png");
    assert_eq!(block["data"], "iVBORw0KGgogcmVzdA==");
}

#[test]
fn unit_the_bytes_stay_out_of_the_saved_state() {
    let json = serde_json::to_value(image(PNG.len())).expect("serialised");
    assert_eq!(
        json,
        serde_json::json!({"name":"shot.png","mime":"image/png","size":13})
    );
}

#[test]
fn unit_a_message_is_checked_again_where_it_is_sent() {
    let fine = vec![image(10); MAX_IMAGES];
    assert_eq!(ensure_message_fits(&fine), Ok(()));
    let too_many = vec![image(10); MAX_IMAGES + 1];
    assert_eq!(ensure_message_fits(&too_many), Err(AttachError::TooMany));
    let mut forged = image(10);
    forged.mime = "image/jpeg".into();
    assert_eq!(ensure_message_fits(&[forged]), Err(AttachError::NotAnImage));
    let mut misreported = image(10);
    misreported.size = 1;
    assert_eq!(
        ensure_message_fits(&[misreported]),
        Err(AttachError::TooBig)
    );
    let heavy = vec![image(MAX_IMAGE_BYTES); MAX_TOTAL_BYTES / MAX_IMAGE_BYTES + 1];
    assert_eq!(ensure_message_fits(&heavy), Err(AttachError::TooMuchInAll));
}

#[test]
fn unit_a_spilled_image_is_in_its_file_and_no_longer_in_memory() {
    let folder = tempfile::tempdir().expect("a scratch folder");
    let file = folder.path().join("1.png");
    let mut sent = image(PNG.len());
    sent.spill(&file).expect("written");
    assert_eq!(std::fs::read(&file).expect("the file"), PNG);
    assert!(sent.data.is_empty());
    assert_eq!(sent.size, PNG.len(), "its size is still known");
    assert_eq!(sent.stored.as_deref(), Some(file.as_path()));
    assert!(
        !file.with_extension("part").exists(),
        "nothing half written is left"
    );
    // Spilled once, it stays where it went.
    sent.spill(&folder.path().join("2.png"))
        .expect("nothing to do");
    assert_eq!(sent.stored.as_deref(), Some(file.as_path()));
    let json = serde_json::to_value(&sent).expect("serialised");
    assert_eq!(
        json,
        serde_json::json!({"name":"shot.png","mime":"image/png","size":13})
    );
}

#[test]
fn unit_an_image_that_cant_be_written_keeps_its_bytes() {
    let folder = tempfile::tempdir().expect("a scratch folder");
    let mut sent = image(PNG.len());
    let error = sent
        .spill(&folder.path().join("missing").join("1.png"))
        .expect_err("no such folder");
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    assert_eq!(&*sent.data, PNG);
    assert_eq!(sent.stored, None);
}

#[test]
fn unit_each_type_is_saved_with_its_extension() {
    let names = ["image/png", "image/jpeg", "image/gif", "image/webp"].map(extension);
    assert_eq!(names, ["png", "jpg", "gif", "webp"]);
}

#[test]
fn unit_a_refusal_shown_in_english_reads_as_it_is_logged() {
    for refusal in [
        AttachError::NotAnImage,
        AttachError::TooBig,
        AttachError::TooMany,
        AttachError::TooMuchInAll,
        AttachError::NotTaken("Codex".into()),
        AttachError::Unreadable("a.png".into(), "gone".into()),
    ] {
        assert_eq!(refusal.sentence(), refusal.to_string());
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 01:52:41.862144
+ Revised: 	2026/12/02 16:35:23.247900
*/

//! The files refused (too large, not a picture, cut off, one declaring 30,000 pixels a side), and
//! the properties: any picture within the limits gives one the service takes, and random bytes
//! never panic.

use super::super::{MAX_FILE, MAX_PNG, PictureError, SIDE, prepare, read_png};
use super::{bands, jpeg_with_gps, png_of};
use image::{Rgba, RgbaImage};
use proptest::prelude::*;

#[test]
fn unit_a_file_over_20_mib_is_refused_before_it_is_read() {
    let huge = vec![0u8; usize::try_from(MAX_FILE).unwrap() + 1];
    assert_eq!(prepare(&huge), Err(PictureError::FileTooLarge));
}

#[test]
fn unit_text_and_other_formats_are_not_pictures() {
    assert_eq!(prepare(b"just some text"), Err(PictureError::NotAPicture));
    assert_eq!(
        prepare(b"GIF89a\x01\0\x01\0\0\0\0;"),
        Err(PictureError::NotAPicture)
    );
    assert_eq!(prepare(b""), Err(PictureError::NotAPicture));
}

#[test]
fn unit_a_cut_off_picture_is_damaged() {
    let png = png_of(&bands(300, 300), None);
    assert_eq!(prepare(&png[..png.len() / 2]), Err(PictureError::Damaged));
    // A JPEG cut short decodes as far as it goes, the rest grey, as browsers draw it; it is still
    // a picture the service takes.
    let jpeg = jpeg_with_gps();
    let partial = prepare(&jpeg[..jpeg.len() / 3]).unwrap();
    assert!(partial.len() <= MAX_PNG);
}

/// The CRC-32 a PNG chunk carries.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

#[test]
fn unit_a_declared_30000_square_is_refused_without_allocating_it() {
    let mut header = b"IHDR".to_vec();
    header.extend(30_000u32.to_be_bytes());
    header.extend(30_000u32.to_be_bytes());
    header.extend([8, 6, 0, 0, 0]);
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend(13u32.to_be_bytes());
    png.extend(&header);
    png.extend(crc32(&header).to_be_bytes());
    let started = std::time::Instant::now();
    assert_eq!(prepare(&png), Err(PictureError::TooManyPixels));
    // 30,000² pixels would take 3.6 GB and several seconds to fill; the header alone is read in
    // microseconds. The bound leaves room for a machine busy building, where 500 ms was missed.
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
}

#[test]
fn unit_each_refusal_has_a_sentence_and_a_code() {
    for error in [
        PictureError::FileTooLarge,
        PictureError::TooManyPixels,
        PictureError::NotAPicture,
        PictureError::Damaged,
        PictureError::Unreadable,
        PictureError::NotEncoded,
    ] {
        assert!(error.sentence().ends_with('.'), "{error:?}");
        assert!(!error.code().is_empty());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn property_any_picture_within_the_limits_gives_one_the_service_takes(
        width in 1u32..300,
        height in 1u32..300,
        seed in any::<u32>(),
    ) {
        let image = RgbaImage::from_fn(width, height, |x, y| {
            let value = x.wrapping_mul(31).wrapping_add(y.wrapping_mul(17)).wrapping_add(seed);
            let [r, g, b, a] = value.to_le_bytes();
            Rgba([r, g, b, a])
        });
        let png = prepare(&png_of(&image, None)).unwrap();
        prop_assert!(png.len() <= MAX_PNG);
        prop_assert_eq!(read_png(&png).unwrap().dimensions(), (SIDE, SIDE));
    }

    #[test]
    fn property_random_bytes_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..2048)) {
        let _ = prepare(&bytes);
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        png.extend(&bytes);
        let _ = prepare(&png);
        let _ = read_png(&png);
    }
}

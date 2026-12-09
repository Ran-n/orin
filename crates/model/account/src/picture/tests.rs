// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:52:41.783815
//+ Revised: 	2026/11/30 03:59:38.233378
// -----------------------------------------------------------------------------

//! Preparing a picture: the centre square of wide, tall and square pictures; each EXIF rotation;
//! a result the service takes, with no metadata; noise that compresses badly still fits; and the
//! files refused, in `tests/refusals.rs`.

use super::{MAX_PNG, SIDE, prepare, read_png};
use image::{
    ImageEncoder, Rgba, RgbaImage,
    codecs::{jpeg::JpegEncoder, png::PngEncoder},
};

const RED: Rgba<u8> = Rgba([220, 30, 30, 255]);
const GREEN: Rgba<u8> = Rgba([30, 200, 60, 255]);
const BLUE: Rgba<u8> = Rgba([30, 60, 220, 255]);
const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);

pub(super) fn png_of(image: &RgbaImage, exif: Option<Vec<u8>>) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = PngEncoder::new(&mut bytes);
    if let Some(exif) = exif {
        encoder.set_exif_metadata(exif).unwrap();
    }
    let (width, height) = image.dimensions();
    encoder
        .write_image(
            image.as_raw(),
            width,
            height,
            image::ExtendedColorType::Rgba8,
        )
        .unwrap();
    bytes
}

/// Three bands across (or down, when tall): the outer ones red and blue, the middle green.
pub(super) fn bands(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        let (at, length) = if width >= height {
            (x, width)
        } else {
            (y, height)
        };
        match at * 4 / length {
            0 => RED,
            3 => BLUE,
            _ => GREEN,
        }
    })
}

fn near(pixel: Rgba<u8>, expected: Rgba<u8>) -> bool {
    pixel
        .0
        .iter()
        .zip(expected.0)
        .all(|(got, want)| got.abs_diff(want) <= 24)
}

fn prepared(bytes: &[u8]) -> RgbaImage {
    read_png(&prepare(bytes).expect("prepared")).expect("a 256 square PNG")
}

#[test]
fn unit_the_centre_square_of_a_wide_and_a_tall_picture_is_kept() {
    for (width, height) in [(800, 200), (200, 800)] {
        let square = prepared(&png_of(&bands(width, height), None));
        assert_eq!(square.dimensions(), (SIDE, SIDE));
        for (x, y) in [(2, 2), (128, 128), (253, 253)] {
            assert!(
                near(*square.get_pixel(x, y), GREEN),
                "{width}x{height} at {x},{y}"
            );
        }
    }
}

#[test]
fn unit_a_square_picture_is_resized_whole() {
    let square = prepared(&png_of(&bands(600, 600), None));
    assert!(near(*square.get_pixel(5, 128), RED));
    assert!(near(*square.get_pixel(128, 128), GREEN));
    assert!(near(*square.get_pixel(250, 128), BLUE));
}

/// An EXIF block with `orientation`, plus a GPS block and a description that must not survive.
fn exif(orientation: u16) -> Vec<u8> {
    let mut exif = b"II*\0".to_vec();
    exif.extend(8u32.to_le_bytes());
    exif.extend(3u16.to_le_bytes());
    let description_at = 8 + 2 + 3 * 12 + 4;
    let gps_at = description_at + 16;
    let entry = |tag: u16, kind: u16, count: u32, value: u32| {
        let mut entry = tag.to_le_bytes().to_vec();
        entry.extend(kind.to_le_bytes());
        entry.extend(count.to_le_bytes());
        entry.extend(value.to_le_bytes());
        entry
    };
    exif.extend(entry(0x010E, 2, 16, description_at));
    exif.extend(entry(0x0112, 3, 1, u32::from(orientation)));
    exif.extend(entry(0x8825, 4, 1, gps_at));
    exif.extend(0u32.to_le_bytes());
    exif.extend(b"GPS-SECRET-HOME\0");
    exif.extend(1u16.to_le_bytes());
    exif.extend(entry(0x0001, 2, 2, u32::from_le_bytes(*b"N\0\0\0")));
    exif.extend(0u32.to_le_bytes());
    exif
}

#[test]
fn unit_each_exif_rotation_is_applied() {
    // Where the top-left red quarter ends up, by the EXIF orientation.
    let expected = [
        (1, (0, 0)),
        (2, (1, 0)),
        (3, (1, 1)),
        (4, (0, 1)),
        (5, (0, 0)),
        (6, (1, 0)),
        (7, (1, 1)),
        (8, (0, 1)),
    ];
    let source = RgbaImage::from_fn(64, 64, |x, y| if x < 32 && y < 32 { RED } else { WHITE });
    for (orientation, (column, row)) in expected {
        let square = prepared(&png_of(&source, Some(exif(orientation))));
        let at = |c: u32, r: u32| *square.get_pixel(64 + c * 128, 64 + r * 128);
        assert!(
            near(at(column, row), RED),
            "orientation {orientation}: the red quarter moved elsewhere"
        );
        assert!(near(at(1 - column, 1 - row), WHITE), "{orientation}");
    }
}

/// Each chunk's name in `png`, in order.
fn chunks(png: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    let mut at = 8;
    while at + 8 <= png.len() {
        let length = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
        names.push(String::from_utf8_lossy(&png[at + 4..at + 8]).into_owned());
        at += 12 + length;
    }
    names
}

pub(super) fn jpeg_with_gps() -> Vec<u8> {
    let image = image::RgbImage::from_fn(900, 600, |x, y| {
        image::Rgb([(x % 256) as u8, (y % 256) as u8, 90])
    });
    let mut bytes = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut bytes, 90);
    encoder.set_exif_metadata(exif(1)).unwrap();
    encoder
        .write_image(image.as_raw(), 900, 600, image::ExtendedColorType::Rgb8)
        .unwrap();
    bytes
}

#[test]
fn unit_the_result_is_256_square_small_and_holds_no_metadata() {
    let source = jpeg_with_gps();
    assert!(
        source.windows(10).any(|window| window == b"GPS-SECRET"),
        "the source holds the tags"
    );
    let png = prepare(&source).unwrap();
    assert!(png.len() <= MAX_PNG, "{} bytes", png.len());
    assert!(!png.windows(10).any(|window| window == b"GPS-SECRET"));
    for chunk in chunks(&png) {
        assert!(
            ["IHDR", "PLTE", "tRNS", "IDAT", "IEND"].contains(&chunk.as_str()),
            "the PNG holds a {chunk} chunk"
        );
    }
    assert_eq!(read_png(&png).unwrap().dimensions(), (SIDE, SIDE));
}

#[test]
fn unit_noise_that_compresses_badly_is_reduced_to_256_colours_and_fits() {
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let noise = RgbaImage::from_fn(512, 512, |_, _| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let [r, g, b, a, ..] = seed.to_le_bytes();
        Rgba([r, g, b, a])
    });
    let png = prepare(&png_of(&noise, None)).unwrap();
    assert!(png.len() <= MAX_PNG, "{} bytes", png.len());
    assert_eq!(png[25], 3, "an indexed PNG");
    assert!(chunks(&png).contains(&"PLTE".to_owned()));
    assert_eq!(read_png(&png).unwrap().dimensions(), (SIDE, SIDE));
}

mod refusals;

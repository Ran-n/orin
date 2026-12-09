// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 07:07:36.620621
//+ Revised: 	2026/11/30 07:07:36.620621
// -----------------------------------------------------------------------------

//! The snapshot comparison and the update mode that rewrites only failing baselines.

use super::*;

const SIDE: u32 = 100;

fn plain() -> RgbImage {
    RgbImage::from_pixel(SIDE, SIDE, Rgb([20, 30, 40]))
}

/// `plain()` with the first `count` pixels of the top rows painted a clearly different colour.
fn with_changed_pixels(count: u32) -> RgbImage {
    let mut image = plain();
    for index in 0..count {
        image.put_pixel(index % SIDE, index / SIDE, Rgb([200, 30, 40]));
    }
    image
}

fn stored_baseline(image: &RgbImage) -> (tempfile::TempDir, PathBuf) {
    let folder = tempfile::tempdir().expect("temporary folder");
    let path = folder.path().join("sample.png");
    image.save(&path).expect("baseline written");
    (folder, path)
}

fn modified(path: &Path) -> std::time::SystemTime {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .expect("baseline time")
}

#[test]
fn snapshot_diff_ignores_small_channel_variation() {
    let expected = RgbImage::from_pixel(2, 2, Rgb([20, 30, 40]));
    let actual = RgbImage::from_pixel(2, 2, Rgb([28, 22, 48]));
    assert_eq!(difference(&expected, &actual).0, 0);
}

#[test]
fn snapshot_diff_marks_changed_pixels() {
    let expected = RgbImage::from_pixel(2, 2, Rgb([20, 30, 40]));
    let mut actual = expected.clone();
    actual.put_pixel(1, 0, Rgb([30, 30, 40]));
    let (changed, diff) = difference(&expected, &actual);
    assert_eq!(changed, 1);
    assert_eq!(diff.get_pixel(1, 0), &Rgb([255, 0, 80]));
}

#[test]
fn an_update_keeps_a_baseline_that_differs_only_within_the_tolerance() {
    let (_folder, path) = stored_baseline(&plain());
    let before = modified(&path);
    let mut out = Vec::new();
    // 10 of 10,000 pixels (0.1%) changed, plus channel noise everywhere: compare mode passes.
    let mut actual = with_changed_pixels(10);
    actual.put_pixel(SIDE - 1, SIDE - 1, Rgb([26, 24, 46]));
    let written = record(&path, "sample", &actual, &mut out).expect("recorded");
    assert!(!written, "a matching image is not rewritten");
    assert!(
        out.is_empty(),
        "no UPDATED line: {}",
        String::from_utf8_lossy(&out)
    );
    assert_eq!(modified(&path), before);
    assert_eq!(image::open(&path).expect("baseline").into_rgb8(), plain());
}

#[test]
fn an_update_rewrites_a_baseline_that_would_fail_and_says_so() {
    let (_folder, path) = stored_baseline(&plain());
    let mut out = Vec::new();
    // 100 of 10,000 pixels (1%) changed: over the 0.2% compare-mode limit.
    let actual = with_changed_pixels(100);
    let written = record(&path, "sample", &actual, &mut out).expect("recorded");
    assert!(written);
    assert_eq!(String::from_utf8(out).expect("text"), "UPDATED sample\n");
    assert_eq!(image::open(&path).expect("baseline").into_rgb8(), actual);
}

#[test]
fn an_update_rewrites_a_baseline_of_another_size() {
    let (_folder, path) = stored_baseline(&RgbImage::from_pixel(4, 4, Rgb([20, 30, 40])));
    let mut out = Vec::new();
    assert!(record(&path, "sample", &plain(), &mut out).expect("recorded"));
    assert_eq!(String::from_utf8(out).expect("text"), "UPDATED sample\n");
}

#[test]
fn an_update_writes_a_missing_baseline() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let path = folder.path().join("new/sample.png");
    let mut out = Vec::new();
    assert!(record(&path, "sample", &plain(), &mut out).expect("recorded"));
    assert_eq!(String::from_utf8(out).expect("text"), "UPDATED sample\n");
    assert_eq!(image::open(&path).expect("baseline").into_rgb8(), plain());
}

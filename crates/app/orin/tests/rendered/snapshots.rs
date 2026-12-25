/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:13:23.068665
+ Revised: 	2026/12/24 20:54:49.322649
*/

//! Compares a capture with its reviewed baseline, or records it with `ORIN_UPDATE_BASELINES=1`.
//!
//! An update run compares first, with the same tolerance, and rewrites only the baselines that
//! would fail (or are missing), printing `UPDATED <name>` for each so the reviewer knows which
//! images to look at.

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use image::{Rgb, RgbImage};

/// Text and shapes are drawn a little differently by each system, so each has its own images.
pub(super) const TARGET: &str = env::consts::OS;

const MAX_CHANNEL_DIFFERENCE: u8 = 8;
const MAX_CHANGED_FRACTION: f64 = 0.002;

/// Keep `image` among the artifacts of a failing test, to be looked at.
pub fn keep(name: &str, image: &RgbImage) {
    let artifacts = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/rendered/artifacts")
        .join(TARGET);
    let kept = fs::create_dir_all(&artifacts).map_err(anyhow::Error::from);
    let kept = kept.and_then(|()| Ok(image.save(artifacts.join(format!("{name}.png")))?));
    if let Err(error) = kept {
        super::note::note(&format!("{name} could not be kept: {error:#}"));
    }
}

pub fn assert_snapshot(name: &str, actual: &RgbImage) -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/rendered");
    let baseline = root
        .join("baselines")
        .join(TARGET)
        .join(format!("{name}.png"));
    if env::var("ORIN_UPDATE_BASELINES").as_deref() == Ok("1") {
        record(&baseline, name, actual, &mut io::stdout())?;
        return Ok(());
    }
    let expected = image::open(&baseline)
        .with_context(|| {
            format!(
                "missing or invalid reviewed baseline {}",
                baseline.display()
            )
        })?
        .into_rgb8();
    let artifacts = root.join("artifacts").join(TARGET);
    fs::create_dir_all(&artifacts)?;
    actual.save(artifacts.join(format!("{name}-actual.png")))?;
    ensure!(
        actual.dimensions() == expected.dimensions(),
        "snapshot dimensions changed for {name}"
    );
    let comparison = Comparison::of(&expected, actual);
    if !comparison.matches() {
        comparison
            .diff
            .save(artifacts.join(format!("{name}-diff.png")))?;
    }
    ensure!(
        comparison.matches(),
        "{name}: {} pixels ({:.3}%) changed; inspect actual/diff artifacts",
        comparison.changed,
        comparison.fraction * 100.0
    );
    Ok(())
}

/// Writes `actual` over `baseline` only when the compare-mode check would fail or there is no
/// readable baseline, and reports each write on `out`. Returns whether the image was written.
fn record(baseline: &Path, name: &str, actual: &RgbImage, out: &mut dyn Write) -> Result<bool> {
    if baseline_matches(baseline, actual) {
        return Ok(false);
    }
    fs::create_dir_all(baseline.parent().context("baseline has no parent")?)?;
    actual
        .save(baseline)
        .with_context(|| format!("writing baseline {}", baseline.display()))?;
    writeln!(out, "UPDATED {name}")?;
    Ok(true)
}

/// Whether a readable baseline exists that compare mode would accept for `actual`.
fn baseline_matches(baseline: &Path, actual: &RgbImage) -> bool {
    let Ok(expected) = image::open(baseline) else {
        return false;
    };
    let expected = expected.into_rgb8();
    expected.dimensions() == actual.dimensions() && Comparison::of(&expected, actual).matches()
}

/// How far a capture is from its baseline, with the image that marks the changed pixels.
struct Comparison {
    changed: usize,
    fraction: f64,
    diff: RgbImage,
}

impl Comparison {
    fn of(expected: &RgbImage, actual: &RgbImage) -> Self {
        let (changed, diff) = difference(expected, actual);
        let fraction = changed as f64 / (actual.width() as f64 * actual.height() as f64);
        Self {
            changed,
            fraction,
            diff,
        }
    }

    fn matches(&self) -> bool {
        self.fraction <= MAX_CHANGED_FRACTION
    }
}

fn difference(expected: &RgbImage, actual: &RgbImage) -> (usize, RgbImage) {
    let mut changed = 0;
    let diff = RgbImage::from_fn(actual.width(), actual.height(), |x, y| {
        let before = expected.get_pixel(x, y);
        let after = actual.get_pixel(x, y);
        if before
            .0
            .iter()
            .zip(after.0)
            .any(|(left, right)| left.abs_diff(right) > MAX_CHANNEL_DIFFERENCE)
        {
            changed += 1;
            Rgb([255, 0, 80])
        } else {
            Rgb([after[0] / 4, after[1] / 4, after[2] / 4])
        }
    });
    (changed, diff)
}

#[cfg(test)]
mod tests;

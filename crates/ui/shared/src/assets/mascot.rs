/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:40.021544
+ Revised: 	2026/12/02 16:35:30.273892
*/

//! The mascot, resampled to the size each place draws it at, through the shared frame cache.

use super::frames::{self, Source};
use crate::mascot_frame::trimmed_square;
use gpui::ImageSource;
use image::RgbaImage;
use std::sync::{Arc, OnceLock};

const MASCOT_PNG: &[u8] = include_bytes!("../../../../../assets/branding/orin-mascot.png");
/// The largest size the mascot is resampled to, in device pixels.
const MAX_PIXELS: u32 = 1024;

/// The mascot resampled to exactly `pixels` device pixels square.
///
/// The art fills the square's longer side: the PNG's transparent margin is trimmed first, so the
/// mascot is as large as its slot allows.
pub fn mascot(pixels: u32) -> ImageSource {
    let pixels = pixels.clamp(1, MAX_PIXELS);
    ImageSource::Render(frames::frame(Source::Mascot, pixels, || source().clone()))
}

/// The decoded source without its transparent margin, shared by every size. The embedded PNG is verified by tests, so a decode
/// failure is a build defect; it is logged and drawn as a transparent square rather than crashing.
pub(super) fn source() -> &'static Arc<RgbaImage> {
    static SOURCE: OnceLock<Arc<RgbaImage>> = OnceLock::new();
    SOURCE.get_or_init(|| match image::load_from_memory(MASCOT_PNG) {
        Ok(image) => Arc::new(trimmed_square(&image.into_rgba8())),
        Err(error) => {
            tracing::error!(target: "orin::desktop", %error, "Embedded mascot could not be decoded");
            Arc::new(RgbaImage::new(1, 1))
        }
    })
}

#[cfg(test)]
pub(super) fn resampled(pixels: u32) -> RgbaImage {
    frames::resampled(source(), pixels)
}

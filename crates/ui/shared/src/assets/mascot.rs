// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:40.021544
//+ Revised: 	2026/11/18 09:50:16.708613
// -----------------------------------------------------------------------------

//! The mascot, resampled to the size each place draws it at.

use crate::mascot_frame::trimmed_square;
use gpui::{ImageSource, RenderImage};
use image::{Frame, RgbaImage, imageops::FilterType};
use std::{
    cell::RefCell,
    collections::HashMap,
    sync::{Arc, OnceLock},
};

const MASCOT_PNG: &[u8] = include_bytes!("../../../../../assets/branding/orin-mascot.png");
/// The largest size the mascot is resampled to, in device pixels.
const MAX_PIXELS: u32 = 1024;

/// The mascot resampled to exactly `pixels` device pixels square.
///
/// The art fills the square's longer side: the PNG's transparent margin is trimmed first, so the
/// mascot is as large as its slot allows. Letting the GPU shrink it to a few dozen pixels in one step skips most
/// source pixels and looks jagged, so it is resampled once with a Lanczos filter and cached per size.
pub fn mascot(pixels: u32) -> ImageSource {
    thread_local! {
        static CACHE: RefCell<HashMap<u32, Arc<RenderImage>>> = RefCell::new(HashMap::new());
    }
    let pixels = pixels.clamp(1, MAX_PIXELS);
    let image = CACHE.with(|cache| {
        cache
            .borrow_mut()
            .entry(pixels)
            .or_insert_with(|| Arc::new(RenderImage::new(vec![Frame::new(resampled(pixels))])))
            .clone()
    });
    ImageSource::Render(image)
}

/// The decoded source without its transparent margin, shared by every size. The embedded PNG is verified by tests, so a decode
/// failure is a build defect; it is logged and drawn as a transparent square rather than crashing.
pub(super) fn source() -> &'static RgbaImage {
    static SOURCE: OnceLock<RgbaImage> = OnceLock::new();
    SOURCE.get_or_init(|| match image::load_from_memory(MASCOT_PNG) {
        Ok(image) => trimmed_square(&image.into_rgba8()),
        Err(error) => {
            tracing::error!(target: "orin::desktop", %error, "Embedded mascot could not be decoded");
            RgbaImage::new(1, 1)
        }
    })
}

pub(super) fn resampled(pixels: u32) -> RgbaImage {
    let mut image = image::imageops::resize(source(), pixels, pixels, FilterType::Lanczos3);
    // GPUI uploads image frames as BGRA.
    for pixel in image.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    image
}

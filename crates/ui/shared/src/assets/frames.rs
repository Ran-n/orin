// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:36.565799
//+ Revised: 	2026/11/30 03:59:36.565799
// -----------------------------------------------------------------------------

//! Pictures resampled once to the exact device pixels each place draws them at, and kept per size:
//! letting the GPU shrink a large picture to a few dozen pixels in one step skips most source
//! pixels and looks jagged, so each size is resampled with a Lanczos filter instead. The mascot
//! and the account's picture both draw through it.

use gpui::RenderImage;
use image::{Frame, RgbaImage, imageops::FilterType};
use std::{cell::RefCell, collections::VecDeque, sync::Arc};

/// The most sizes kept; the oldest goes first. The window draws a handful of sizes of two or three
/// pictures, so this only bounds a run that changes its picture many times.
const KEPT: usize = 48;

/// What a drawn picture is: the mascot, or one of the account's, by its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    Mascot,
    Picture(u64),
}

/// A picture at one size: what it is, its pixels, and the frame drawn from it.
type Kept = ((Source, u32), Arc<RenderImage>);

thread_local! {
    static FRAMES: RefCell<VecDeque<Kept>> = const { RefCell::new(VecDeque::new()) };
}

/// `source` resampled to exactly `pixels` square, from the cache when it was drawn at that size.
pub fn frame(of: Source, pixels: u32, source: impl FnOnce() -> Arc<RgbaImage>) -> Arc<RenderImage> {
    let key = (of, pixels.max(1));
    FRAMES.with(|frames| {
        let mut frames = frames.borrow_mut();
        if let Some((_, image)) = frames.iter().find(|(kept, _)| *kept == key) {
            return image.clone();
        }
        let image = Arc::new(RenderImage::new(vec![Frame::new(resampled(
            &source(),
            key.1,
        ))]));
        if frames.len() == KEPT {
            frames.pop_front();
        }
        frames.push_back((key, image.clone()));
        image
    })
}

/// `source` at `pixels` square, as GPUI uploads it: BGRA.
pub fn resampled(source: &RgbaImage, pixels: u32) -> RgbaImage {
    let mut image = image::imageops::resize(source, pixels, pixels, FilterType::Lanczos3);
    for pixel in image.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    image
}

#[cfg(test)]
mod tests {
    use super::{KEPT, Source, frame};
    use image::{Rgba, RgbaImage};
    use std::sync::Arc;

    fn red() -> Arc<RgbaImage> {
        Arc::new(RgbaImage::from_pixel(256, 256, Rgba([200, 10, 20, 255])))
    }

    #[test]
    fn unit_each_size_is_resampled_once_to_its_exact_pixels_in_bgra() {
        let first = frame(Source::Picture(9_001), 144, red);
        let again = frame(Source::Picture(9_001), 144, || {
            panic!("drawn from the cache")
        });
        assert!(Arc::ptr_eq(&first, &again));
        let size = first.size(0);
        assert_eq!((size.width.0, size.height.0), (144, 144));
        let bytes = first.as_bytes(0).unwrap();
        assert_eq!(&bytes[..4], &[20, 10, 200, 255], "blue and red swapped");
    }

    #[test]
    fn unit_the_cache_is_bounded() {
        for pixels in 1..=u32::try_from(KEPT).unwrap() + 4 {
            frame(Source::Picture(9_002), pixels, red);
        }
        let evicted = std::cell::Cell::new(false);
        frame(Source::Picture(9_002), 1, || {
            evicted.set(true);
            red()
        });
        assert!(evicted.get(), "the oldest size went first");
    }
}

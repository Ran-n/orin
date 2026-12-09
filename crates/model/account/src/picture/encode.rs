// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:52:41.696566
//+ Revised: 	2026/11/30 03:59:38.103776
// -----------------------------------------------------------------------------

//! Writing the 256 × 256 picture as a PNG with only the chunks pixels need: true colour when that
//! fits the service's 128 KiB, else 256 colours, whose 64 KiB of pixels always fit.

use super::{MAX_PNG, PictureError};
use color_quant::NeuQuant;
use image::RgbaImage;
use png::{BitDepth, ColorType, Compression, Encoder};

/// How finely the colours are sampled when they are reduced; 1 is the finest, 30 the coarsest.
const SAMPLING: i32 = 10;
const COLOURS: usize = 256;

/// The smallest PNG of `image` that the service takes.
pub(super) fn smallest(image: &RgbaImage) -> Result<Vec<u8>, PictureError> {
    let full = true_colour(image)?;
    if full.len() <= MAX_PNG {
        return Ok(full);
    }
    tracing::info!(target: "orin::account", bytes = full.len(), "The picture is reduced to 256 colours to fit");
    let reduced = indexed(image)?;
    if reduced.len() <= MAX_PNG {
        Ok(reduced)
    } else {
        Err(PictureError::NotEncoded)
    }
}

/// The picture with every colour it has, and its transparency.
fn true_colour(image: &RgbaImage) -> Result<Vec<u8>, PictureError> {
    write(image, ColorType::Rgba, |_| {}, image.as_raw())
}

/// The picture in 256 colours chosen for it, transparency kept per colour.
fn indexed(image: &RgbaImage) -> Result<Vec<u8>, PictureError> {
    let quantizer = NeuQuant::new(SAMPLING, COLOURS, image.as_raw());
    let indices: Vec<u8> = image
        .pixels()
        .map(|pixel| u8::try_from(quantizer.index_of(&pixel.0)).unwrap_or(u8::MAX))
        .collect();
    let map = quantizer.color_map_rgba();
    let palette: Vec<u8> = map
        .chunks(4)
        .flat_map(|rgba| [rgba[0], rgba[1], rgba[2]])
        .collect();
    let alpha: Vec<u8> = map.chunks(4).map(|rgba| rgba[3]).collect();
    let set = move |encoder: &mut Encoder<'_, &mut Vec<u8>>| {
        encoder.set_palette(palette);
        encoder.set_trns(alpha);
    };
    write(image, ColorType::Indexed, set, &indices)
}

/// Encode `pixels` of `image`'s size as `color`, with `extra` setting what that colour type needs.
fn write(
    image: &RgbaImage,
    color: ColorType,
    extra: impl FnOnce(&mut Encoder<'_, &mut Vec<u8>>),
    pixels: &[u8],
) -> Result<Vec<u8>, PictureError> {
    let mut bytes = Vec::new();
    {
        let mut encoder = Encoder::new(&mut bytes, image.width(), image.height());
        encoder.set_color(color);
        encoder.set_depth(BitDepth::Eight);
        encoder.set_compression(Compression::High);
        extra(&mut encoder);
        let mut writer = encoder.write_header().map_err(not_encoded)?;
        writer.write_image_data(pixels).map_err(not_encoded)?;
        writer.finish().map_err(not_encoded)?;
    }
    Ok(bytes)
}

fn not_encoded(error: png::EncodingError) -> PictureError {
    tracing::error!(target: "orin::account", %error, "The picture couldn't be encoded");
    PictureError::NotEncoded
}

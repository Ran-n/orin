// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:52:41.608381
//+ Revised: 	2026/11/30 03:59:38.302884
// -----------------------------------------------------------------------------

//! The profile picture as the service takes it: a chosen PNG, JPEG or WebP of at most 20 MiB and
//! 8,192 pixels a side, turned the way its EXIF says, cut to its centre square, resized to
//! 256 × 256 and saved as a PNG without metadata of at most 128 KiB. Pure functions over bytes;
//! nothing here reads a file or draws.

pub mod cache;
mod encode;

pub use cache::PictureCache;

use image::{
    DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, RgbaImage, imageops::FilterType,
};
use std::io::Cursor;

/// The largest file Orin reads as a picture.
pub const MAX_FILE: u64 = 20 * 1024 * 1024;
/// The longest side a chosen picture may have.
pub const MAX_SIDE: u32 = 8_192;
/// The side of the picture the service keeps.
pub const SIDE: u32 = 256;
/// The largest PNG the service takes.
pub const MAX_PNG: usize = 128 * 1024;
/// What decoding may hold at once: the largest picture's pixels, with room for its decoder.
const MAX_ALLOC: u64 = (MAX_SIDE as u64) * (MAX_SIDE as u64) * 4 + 32 * 1024 * 1024;

/// Why a picture couldn't be used.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PictureError {
    #[error("the file is over 20 MiB")]
    FileTooLarge,
    #[error("the picture is over 8192 pixels a side")]
    TooManyPixels,
    #[error("not a PNG, JPEG or WebP picture")]
    NotAPicture,
    #[error("the picture is damaged or cut off")]
    Damaged,
    #[error("the file couldn't be read")]
    Unreadable,
    #[error("the picture couldn't be saved")]
    NotEncoded,
}

impl PictureError {
    /// What the card says.
    pub fn sentence(&self) -> &'static str {
        match self {
            Self::FileTooLarge => "That file is over 20 MiB. Choose a smaller picture.",
            Self::TooManyPixels => {
                "That picture is over 8,192 pixels a side. Choose a smaller one."
            }
            Self::NotAPicture => "Choose a PNG, JPEG or WebP picture.",
            Self::Damaged => "That picture is damaged or cut off. Choose another one.",
            Self::Unreadable => "Orin couldn't read that file. Choose another one.",
            Self::NotEncoded => "Orin couldn't prepare that picture. Try another one.",
        }
    }

    /// Its name in the log and the test driver.
    pub fn code(&self) -> &'static str {
        match self {
            Self::FileTooLarge => "file_too_large",
            Self::TooManyPixels => "too_many_pixels",
            Self::NotAPicture => "not_a_picture",
            Self::Damaged => "damaged",
            Self::Unreadable => "unreadable_file",
            Self::NotEncoded => "not_encoded",
        }
    }
}

/// A chosen picture's bytes as the PNG the service takes.
pub fn prepare(bytes: &[u8]) -> Result<Vec<u8>, PictureError> {
    if bytes.len() as u64 > MAX_FILE {
        return Err(PictureError::FileTooLarge);
    }
    let square = square(decode(bytes)?);
    encode::smallest(&square)
}

/// The picture, decoded within the limits and turned upright.
pub fn decode(bytes: &[u8]) -> Result<DynamicImage, PictureError> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| PictureError::Unreadable)?;
    if !matches!(
        reader.format(),
        Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP)
    ) {
        return Err(PictureError::NotAPicture);
    }
    reader.limits(limits());
    let mut decoder = reader.into_decoder().map_err(refusal)?;
    // A picture without EXIF, or with one that can't be read, is shown as it is stored.
    let orientation = decoder.orientation().ok();
    let mut image = DynamicImage::from_decoder(decoder).map_err(refusal)?;
    if let Some(orientation) = orientation {
        image.apply_orientation(orientation);
    }
    Ok(image)
}

/// The limits, set before anything is decoded, so a picture that declares itself huge is refused
/// before its pixels are allocated.
fn limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_ALLOC);
    limits
}

fn refusal(error: image::ImageError) -> PictureError {
    match error {
        image::ImageError::Limits(_) => PictureError::TooManyPixels,
        image::ImageError::Unsupported(_) => PictureError::NotAPicture,
        _ => PictureError::Damaged,
    }
}

/// The centre square of `image`, resized to [`SIDE`] with Lanczos, as the mascot is.
pub fn square(image: DynamicImage) -> RgbaImage {
    let (width, height) = (image.width(), image.height());
    let side = width.min(height).max(1);
    let (left, top) = (
        (width - side.min(width)) / 2,
        (height - side.min(height)) / 2,
    );
    let cropped = image.crop_imm(left, top, side, side).into_rgba8();
    image::imageops::resize(&cropped, SIDE, SIDE, FilterType::Lanczos3)
}

/// A PNG the service would take: [`SIDE`] square, decoded whole. The cached copy is read with it,
/// so a damaged one is found.
pub fn read_png(bytes: &[u8]) -> Result<RgbaImage, PictureError> {
    let reader = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png);
    let image = reader.decode().map_err(refusal)?.into_rgba8();
    if image.dimensions() == (SIDE, SIDE) {
        Ok(image)
    } else {
        Err(PictureError::Damaged)
    }
}

#[cfg(test)]
mod tests;

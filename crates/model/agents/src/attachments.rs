/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 03:04:29.430874
+ Revised: 	2026/12/27 03:43:35.987341
*/

//! Images sent with a message: which files are images an agent can read, the limits on them, how
//! they go over ACP, and moving a sent one's bytes out of memory into a file.
//!
//! The type is read from the file's first bytes, never its name: a `.png` that holds text would
//! otherwise reach the agent as a broken image.

#[cfg(test)]
mod file_tests;
#[cfg(test)]
mod tests;

use crate::texts::requests as texts;
use serde::{Deserialize, Serialize};
use std::{
    fmt, io,
    path::{Path, PathBuf},
    sync::Arc,
};

/// The largest image Anthropic's API takes in one request.
pub const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024;
/// The most images a message can hold, as Anthropic's API allows per request.
pub const MAX_IMAGES: usize = 20;
/// The most bytes of images in one message: base64 makes them a third larger, and the whole
/// request has to stay under the API's 32 MB.
pub const MAX_TOTAL_BYTES: usize = 20 * 1024 * 1024;

/// An image attached to a message. Its bytes are shared, never copied: snapshots of the
/// conversation are cloned many times a second while the agent streams.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageAttachment {
    /// The file name, or `Pasted image N.png` for one from the clipboard.
    pub name: String,
    /// `image/png`, `image/jpeg`, `image/gif` or `image/webp`.
    pub mime: String,
    /// The image itself; not written out with the conversation's state, only its size is. Empty
    /// once the image is `stored`.
    #[serde(skip)]
    pub data: Arc<[u8]>,
    pub size: usize,
    /// The file a sent image's bytes were moved to (see [`ImageAttachment::spill`]); `None` while
    /// they are in memory.
    #[serde(skip)]
    pub stored: Option<PathBuf>,
}

impl fmt::Debug for ImageAttachment {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ImageAttachment")
            .field("name", &self.name)
            .field("mime", &self.mime)
            .field("size", &self.size)
            .field("stored", &self.stored)
            .finish()
    }
}

/// Why an image can't be attached, in English for the log; the message box shows
/// [`AttachError::sentence`].
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AttachError {
    #[error("Only PNG, JPEG, GIF and WebP images can be attached.")]
    NotAnImage,
    #[error("Images can be at most 5 MB.")]
    TooBig,
    #[error("A message can hold 20 images.")]
    TooMany,
    #[error("A message's images can add up to 20 MB.")]
    TooMuchInAll,
    #[error("{0} doesn't take images.")]
    NotTaken(String),
    #[error("Couldn't read {0}: {1}")]
    Unreadable(String, String),
}

impl AttachError {
    /// Why, in the language in use.
    pub fn sentence(&self) -> String {
        match self {
            Self::NotAnImage => texts::not_an_image().to_owned(),
            Self::TooBig => texts::image_too_big().to_owned(),
            Self::TooMany => texts::too_many_images().to_owned(),
            Self::TooMuchInAll => texts::images_too_big_together().to_owned(),
            Self::NotTaken(engine) => texts::images_not_taken(engine),
            Self::Unreadable(file, reason) => texts::image_unreadable(file, reason),
        }
    }
}

/// The image type of `bytes` by their signature, as ACP names it; `None` for anything else.
pub fn image_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("image/gif")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

impl ImageAttachment {
    /// An attachment named `name` holding `bytes`, when they are an image of an accepted type and
    /// size.
    pub fn new(name: impl Into<String>, bytes: Vec<u8>) -> Result<Self, AttachError> {
        let mime = image_type(&bytes).ok_or(AttachError::NotAnImage)?;
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(AttachError::TooBig);
        }
        Ok(Self {
            name: name.into(),
            mime: mime.to_owned(),
            size: bytes.len(),
            data: bytes.into(),
            stored: None,
        })
    }

    /// The image in the file at `path`.
    pub fn read(path: &Path) -> Result<Self, AttachError> {
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        // Refuse a huge file before reading it all.
        let length = std::fs::metadata(path)
            .map_err(|error| AttachError::Unreadable(name.clone(), error.to_string()))?
            .len();
        if length > MAX_IMAGE_BYTES as u64 {
            return Err(AttachError::TooBig);
        }
        let bytes = std::fs::read(path)
            .map_err(|error| AttachError::Unreadable(name.clone(), error.to_string()))?;
        Self::new(name, bytes)
    }

    /// Move the image's bytes into `file`, written whole or not at all, and let go of them in
    /// memory. When the write fails nothing changes: the bytes stay, and the error says why.
    pub fn spill(&mut self, file: &Path) -> io::Result<()> {
        if self.stored.is_some() {
            return Ok(());
        }
        write_whole(file, &self.data)?;
        self.stored = Some(file.to_path_buf());
        self.data = Arc::from(Vec::new());
        Ok(())
    }
}

/// Write `bytes` beside `file`, then rename them onto it, so a reader never finds half an image.
/// A partial write is deleted.
fn write_whole(file: &Path, bytes: &[u8]) -> io::Result<()> {
    let partial = file.with_extension("part");
    let written = std::fs::write(&partial, bytes).and_then(|()| std::fs::rename(&partial, file));
    if written.is_err()
        && let Err(error) = std::fs::remove_file(&partial)
        && error.kind() != io::ErrorKind::NotFound
    {
        tracing::warn!(target: "orin::agents", %error, path = %partial.display(), "a partly written image could not be deleted");
    }
    written
}

/// The file extension an image of type `mime` is saved with.
pub fn extension(mime: &str) -> &'static str {
    match mime {
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        _ => "png",
    }
}

/// Whether `next` fits beside the images already in `attached`.
pub fn ensure_fits(
    attached: &[ImageAttachment],
    next: &ImageAttachment,
) -> Result<(), AttachError> {
    if attached.len() >= MAX_IMAGES {
        return Err(AttachError::TooMany);
    }
    let total: usize = attached.iter().map(|image| image.size).sum();
    if total + next.size > MAX_TOTAL_BYTES {
        return Err(AttachError::TooMuchInAll);
    }
    Ok(())
}

/// Whether every image of a message is one `ImageAttachment::new` would accept, and all of them
/// fit in one message together. Checked again where a message is sent, since an attachment's
/// fields can be filled by any caller.
pub fn ensure_message_fits(images: &[ImageAttachment]) -> Result<(), AttachError> {
    for (index, image) in images.iter().enumerate() {
        if image_type(&image.data) != Some(image.mime.as_str()) {
            return Err(AttachError::NotAnImage);
        }
        if image.data.len() > MAX_IMAGE_BYTES || image.size != image.data.len() {
            return Err(AttachError::TooBig);
        }
        ensure_fits(&images[..index], image)?;
    }
    Ok(())
}

/// The ACP content block for `image`.
pub(crate) fn content_block(image: &ImageAttachment) -> serde_json::Value {
    use base64::Engine;
    let data = base64::engine::general_purpose::STANDARD.encode(&image.data);
    serde_json::json!({"type":"image","mimeType":image.mime,"data":data})
}

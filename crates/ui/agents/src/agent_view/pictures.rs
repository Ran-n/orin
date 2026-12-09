/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 23:10:24.687502
+ Revised: 	2026/12/02 16:35:29.136823
*/

//! Each image the conversation shows, ready to draw. A draft's or a queued message's image is
//! drawn from its bytes, decoded once. A sent image is drawn from the file it waits in: GPUI reads
//! and decodes it away from the window, and it is let go as soon as a frame no longer draws it,
//! so only the images on screen are in memory, however many the conversation has sent.
//!
//! Doesn't own: where sent images are written (`orin_agents::image_store`) or how a picture is
//! framed (`agent_layout/attachments.rs`).

use gpui::{App, ImageSource, ImgResourceLoader, Resource, Window};
use orin_agents::ImageAttachment;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

/// The pictures of the images shown.
#[derive(Default)]
pub struct Pictures {
    in_memory: RefCell<HashMap<usize, Kept>>,
    files: RefCell<DrawnFiles>,
    /// Sent images whose file was found gone, each said once in the log.
    missing: Rc<RefCell<HashSet<PathBuf>>>,
}

/// An image in memory decoded for drawing: keyed by where its shared bytes live, so a snapshot's
/// copy of a message finds the same picture. It holds those bytes too, so the address can't be
/// freed and reused by another image while its picture is kept.
struct Kept {
    _bytes: Arc<[u8]>,
    picture: Arc<gpui::Image>,
}

/// The sent images' files drawn since the last frame began, and those GPUI holds decoded.
#[derive(Default)]
struct DrawnFiles {
    drawn: HashSet<PathBuf>,
    held: HashSet<PathBuf>,
}

impl Pictures {
    /// What draws `image`: its file once sent, else its bytes.
    pub fn of(&self, image: &ImageAttachment) -> ImageSource {
        match &image.stored {
            Some(path) => {
                self.files.borrow_mut().drawn.insert(path.clone());
                ImageSource::from(path.clone())
            }
            None => ImageSource::Image(self.decoded(image)),
        }
    }

    fn decoded(&self, image: &ImageAttachment) -> Arc<gpui::Image> {
        let key = image.data.as_ptr() as usize;
        self.in_memory
            .borrow_mut()
            .entry(key)
            .or_insert_with(|| Kept {
                _bytes: Arc::clone(&image.data),
                picture: Arc::new(gpui::Image::from_bytes(
                    format_of(&image.mime),
                    image.data.to_vec(),
                )),
            })
            .picture
            .clone()
    }

    /// Forget the pictures of images in memory no longer shown, keeping those of `kept`.
    pub fn keep_only<'a>(&self, kept: impl Iterator<Item = &'a ImageAttachment>) {
        let keys: HashSet<usize> = kept
            .filter(|image| image.stored.is_none())
            .map(|image| image.data.as_ptr() as usize)
            .collect();
        self.in_memory
            .borrow_mut()
            .retain(|key, _| keys.contains(key));
    }

    /// A frame begins: let GPUI drop the decoded files the last frame didn't draw, from memory and
    /// from the window's textures. A file drawn again is read again.
    pub fn release_undrawn(&self, window: &mut Window, cx: &mut App) {
        let mut files = self.files.borrow_mut();
        let drawn = std::mem::take(&mut files.drawn);
        for path in files.held.difference(&drawn) {
            release(path, window, cx);
        }
        files.held = drawn;
    }

    /// The sent images' files GPUI holds decoded, for the tests.
    #[cfg(test)]
    pub fn held(&self) -> HashSet<PathBuf> {
        let files = self.files.borrow();
        files.held.union(&files.drawn).cloned().collect()
    }

    /// The sent images' files found gone, for the tests.
    #[cfg(test)]
    pub fn missing(&self) -> HashSet<PathBuf> {
        self.missing.borrow().clone()
    }

    /// Note that `path`, a sent image's file, was found gone: a warning, once for each file.
    pub fn unavailable(&self) -> impl Fn(&Path) + 'static {
        let missing = Rc::clone(&self.missing);
        move |path| {
            if missing.borrow_mut().insert(path.to_path_buf()) {
                tracing::warn!(target: "orin::agents", path = %path.display(), "A sent image's file is gone; it shows as unavailable");
            }
        }
    }
}

fn release(path: &Path, window: &mut Window, cx: &mut App) {
    let source = Resource::Path(Arc::from(path));
    if let Some(Ok(image)) = window.get_asset::<ImgResourceLoader>(&source, cx) {
        cx.drop_image(image, Some(window));
    }
    cx.remove_asset::<ImgResourceLoader>(&source);
}

fn format_of(mime: &str) -> gpui::ImageFormat {
    match mime {
        "image/jpeg" => gpui::ImageFormat::Jpeg,
        "image/gif" => gpui::ImageFormat::Gif,
        "image/webp" => gpui::ImageFormat::Webp,
        _ => gpui::ImageFormat::Png,
    }
}

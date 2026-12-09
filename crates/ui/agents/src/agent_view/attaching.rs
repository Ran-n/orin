/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 03:04:35.314825
+ Revised: 	2026/12/02 16:35:28.982648
*/

//! Images attached to the message being written: pasted from the clipboard, dropped on the box,
//! or picked with the paperclip. Each is checked against the agent and the limits before it joins
//! the draft; what is refused says why above the box.
//!
//! Doesn't own: the checks themselves (`orin_agents::attachments`) or how the images are drawn
//! (`agent_layout/attachments.rs`, `pictures.rs`).

use super::AgentView;
use gpui::{Context, PathPromptOptions};
use orin_agents::{
    AttachError, ImageAttachment,
    attachments::{self, ensure_fits, image_type},
};
use std::path::PathBuf;

/// What the box says when the system's file picker couldn't open.
const PICKER_FAILED: &str = "The file picker couldn't open. Drop or paste the images instead.";

/// The file extension a pasted image is named with, from its bytes.
fn extension(bytes: &[u8]) -> &'static str {
    image_type(bytes).map_or("png", attachments::extension)
}

impl AgentView {
    /// Attach `image`, or say why it can't be.
    pub fn attach(&mut self, image: Result<ImageAttachment, AttachError>, cx: &mut Context<Self>) {
        match image.and_then(|image| self.admit(image)) {
            Ok(image) => {
                tracing::debug!(target: "orin::agents", size = image.size, attached = self.attached.len() + 1, "image attached");
                self.attached.push(image);
                self.error = None;
            }
            Err(error) => {
                tracing::warn!(target: "orin::agents", %error, "image not attached");
                self.error = Some(error.to_string());
            }
        }
        cx.notify();
    }

    /// `image` may join the draft: the agent reads images, and it fits beside the others.
    fn admit(&self, image: ImageAttachment) -> Result<ImageAttachment, AttachError> {
        if !self.snapshot.prompt_images {
            return Err(AttachError::NotTaken(
                self.snapshot.provider.label().to_owned(),
            ));
        }
        ensure_fits(&self.attached, &image)?;
        Ok(image)
    }

    /// An image pasted into the message box, named `Pasted image N` in the order pasted.
    pub fn attach_pasted(&mut self, image: &gpui::Image, cx: &mut Context<Self>) {
        self.pasted += 1;
        let bytes = image.bytes().to_vec();
        let name = format!("Pasted image {}.{}", self.pasted, extension(&bytes));
        self.attach(ImageAttachment::new(name, bytes), cx);
    }

    /// Read the files at `paths` away from the window, then attach each in turn.
    pub fn attach_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let read = cx.background_executor().spawn(async move {
            paths
                .iter()
                .map(|path| ImageAttachment::read(path))
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |view, cx| {
            let images = read.await;
            let attached = view.update(cx, |view, cx| {
                for image in images {
                    view.attach(image, cx);
                }
            });
            if attached.is_err() {
                tracing::debug!(target: "orin::agents", "conversation closed before its images were read");
            }
        })
        .detach();
    }

    /// The paperclip: the system's picker, several files at once.
    pub fn pick_images(&mut self, cx: &mut Context<Self>) {
        let asked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Attach".into()),
        });
        cx.spawn(async move |view, cx| {
            let picked = asked.await;
            let shown = view.update(cx, |view, cx| match picked {
                Ok(Ok(picked)) => view.attach_paths(picked.unwrap_or_default(), cx),
                failed => {
                    tracing::warn!(target: "orin::agents", ?failed, "the image picker failed");
                    view.error = Some(PICKER_FAILED.to_owned());
                    cx.notify();
                }
            });
            if shown.is_err() {
                tracing::debug!(target: "orin::agents", "conversation closed while picking images");
            }
        })
        .detach();
    }

    /// Take the attached image at `index` out of the draft.
    pub fn remove_attached(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.attached.len() {
            self.attached.remove(index);
        }
        cx.notify();
    }
}

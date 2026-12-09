/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 03:04:33.333159
+ Revised: 	2026/12/02 16:35:26.830088
*/

//! Images in the message box and in sent messages: 48 px thumbnails with rounded corners, the
//! name on hover, an × to take one out of the draft, the paperclip that picks more, and a mark in
//! place of a sent image whose file is gone.

use super::press::fold_line;
use crate::{
    agent_view::AgentView,
    assets::Icon,
    controls::{Availability, ControlSpec, hint, icon, measured},
    theme,
};
use gpui::{
    AnyElement, Context, Div, ExternalPaths, ObjectFit, SharedString, Stateful, div, img,
    prelude::*, rgb,
};
use orin_agents::{AgentMessage, ImageAttachment};

/// A thumbnail's side, as the Claude Code extension for VS Code draws them.
pub const THUMBNAIL: f32 = 48.0;
/// The side of a sent image opened in the conversation.
pub const OPENED: f32 = 320.0;
const THUMBNAIL_RADIUS: f32 = 6.0;
/// What an opened sent image whose file is gone says.
const UNAVAILABLE: &str = "Image unavailable";

impl AgentView {
    /// What goes with the draft in a row above its text, when anything does: the open file's chip,
    /// then the images.
    pub(super) fn draft_images(&self, cx: &Context<Self>) -> Option<Div> {
        let chip = self.context_chip(cx);
        if self.attached.is_empty() && chip.is_none() {
            return None;
        }
        let thumbnails = self
            .attached
            .iter()
            .enumerate()
            .map(|(index, image)| self.draft_thumbnail(index, image, cx));
        Some(
            theme::row()
                .flex_wrap()
                .gap_2()
                .px_3()
                .pt_3()
                .children(chip)
                .children(thumbnails),
        )
    }

    /// One attached image, with its × in the corner.
    fn draft_thumbnail(
        &self,
        index: usize,
        image: &ImageAttachment,
        cx: &Context<Self>,
    ) -> AnyElement {
        let remove = ControlSpec::new(format!("attached-remove-{index}"), &self.controls, cx)
            .tooltip(format!("Remove {}", image.name))
            .icon(Icon::Close, move |view, _, cx| {
                view.remove_attached(index, cx)
            });
        // A badge of its own, so the × reads over any picture.
        let colors = theme::colors();
        let corner = div()
            .absolute()
            .top_0()
            .right_0()
            .rounded_bl(theme::scaled(THUMBNAIL_RADIUS))
            .bg(rgb(colors.panel))
            .child(remove);
        // Only its × is a control: a draft's picture isn't pressed, and two controls on one spot
        // would hide one from the keyboard ring.
        self.framed(format!("attached-{index}"), image, THUMBNAIL)
            .child(corner)
            .into_any_element()
    }

    /// `image` drawn `side` px square as a control under the key `key`, named on hover.
    pub(super) fn picture(&self, key: String, image: &ImageAttachment, side: f32) -> Stateful<Div> {
        let measure = measured(key.clone(), Availability::Enabled, &self.controls);
        self.framed(key, image, side).child(measure)
    }

    /// `image` drawn `side` px square with rounded corners, named on hover: a thumbnail filled
    /// with its middle, an opened image whole.
    fn framed(&self, key: String, image: &ImageAttachment, side: f32) -> Stateful<Div> {
        let colors = theme::colors();
        let fit = if side > THUMBNAIL {
            ObjectFit::Contain
        } else {
            ObjectFit::Cover
        };
        let picture = img(self.pictures.of(image)).size_full().object_fit(fit);
        let picture = match &image.stored {
            Some(path) => {
                let (note, path) = (self.pictures.unavailable(), path.clone());
                picture.with_fallback(move || {
                    note(&path);
                    unavailable(side)
                })
            }
            None => picture,
        };
        div()
            .id(SharedString::from(key.clone()))
            .relative()
            .flex_shrink_0()
            .size(theme::scaled(side))
            .rounded(theme::scaled(THUMBNAIL_RADIUS))
            .overflow_hidden()
            .border_1()
            .border_color(rgb(colors.border))
            .bg(rgb(colors.raised))
            .tooltip(hint(image.name.clone()))
            .child(picture)
    }

    /// The images sent with the message at `index`: thumbnails, each opening to `OPENED` px (and
    /// folding again) when pressed.
    pub(super) fn sent_images(
        &self,
        index: usize,
        message: &AgentMessage,
        cx: &Context<Self>,
    ) -> Option<Div> {
        if message.attachments.is_empty() {
            return None;
        }
        let pictures = message
            .attachments
            .iter()
            .enumerate()
            .map(|(number, image)| {
                let id = format!("image-{index}-{number}");
                let side = if self.open.contains(&id) {
                    OPENED
                } else {
                    THUMBNAIL
                };
                fold_line(self.picture(id.clone(), image, side), id, cx)
            });
        Some(
            theme::row()
                .flex_wrap()
                .items_start()
                .gap_2()
                .pt_2()
                .children(pictures),
        )
    }

    /// The paperclip, for agents that read images.
    pub(super) fn paperclip(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if !self.snapshot.prompt_images {
            return None;
        }
        let control = ControlSpec::new("agent-attach", &self.controls, cx)
            .tooltip("Attach images (or paste, or drop them here)")
            .icon(Icon::Paperclip, |view, _, cx| view.pick_images(cx));
        Some(control)
    }

    /// The message box takes image files dropped on it, and lights its border while one is held
    /// over it.
    pub(super) fn takes_drops(&self, area: Div, cx: &Context<Self>) -> Div {
        let accent = theme::colors().accent;
        area.drag_over::<ExternalPaths>(move |style, _, _, _| style.border_color(rgb(accent)))
            .on_drop(cx.listener(|view, paths: &ExternalPaths, _, cx| {
                view.attach_paths(paths.paths().to_vec(), cx);
            }))
    }
}

/// What shows in place of a sent image whose file is gone: an image mark, with the words when the
/// image is opened.
fn unavailable(side: f32) -> AnyElement {
    let colors = theme::colors();
    let words = (side > THUMBNAIL).then(|| div().child(UNAVAILABLE));
    theme::column()
        .size_full()
        .items_center()
        .justify_center()
        .gap_1()
        .text_color(rgb(colors.muted))
        .child(icon(Icon::ImageFile, colors.muted))
        .children(words)
        .into_any_element()
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:36.720024
//+ Revised: 	2026/11/30 03:59:36.720024
// -----------------------------------------------------------------------------

//! The account's avatar, one element for every place that draws it (the title bar's Accounts
//! button, the Accounts menu, the account's card): the picture, round and resampled to the exact
//! device pixels of its size so it is crisp at every display scale; without one, the display
//! name's first letter on a colour the username picks; signed out, the person icon. While a change
//! is sent, a veil and a ring over it.

use crate::{
    assets::{
        Icon,
        frames::{self, Source},
    },
    controls::icon,
    theme::{self, Palette},
};
use gpui::{Div, ImageSource, Styled, div, img, prelude::*, px, rgb, rgba};
use orin_account::{Picture, profile};

/// What the avatar shows.
#[derive(Clone, Debug)]
pub enum Face<'a> {
    SignedOut,
    /// The letter, on the colour `username` picks.
    Letter {
        letter: String,
        username: &'a str,
    },
    Picture(&'a Picture),
}

/// Whether a change of the avatar is being sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Busy {
    No,
    Sending,
}

/// The avatar at one place.
pub struct Avatar<'a> {
    pub face: Face<'a>,
    /// Its side at the default text size, in logical pixels; it grows with the text.
    pub size: f32,
    /// The display's scale, so the picture is resampled to the pixels it covers.
    pub scale: f32,
    pub busy: Busy,
}

/// The ring's width, at the default text size.
const RING: f32 = 2.0;
/// The letter's size, against the circle's.
const LETTER: f32 = 0.46;

impl Avatar<'_> {
    /// The device pixels its side covers.
    pub fn pixels(&self) -> u32 {
        device_pixels(theme::metric(self.size), self.scale)
    }

    pub fn into_element(self) -> Div {
        let side = theme::metric(self.size);
        let circle = div()
            .relative()
            .size(px(side))
            .flex_shrink_0()
            .rounded_full()
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center();
        let face = self.face(circle, side);
        match self.busy {
            Busy::No => face,
            Busy::Sending => face.child(veil(side, theme::colors())),
        }
    }

    /// `circle` with the face drawn in it.
    fn face(&self, circle: Div, side: f32) -> Div {
        let colors = theme::colors();
        match &self.face {
            Face::SignedOut => circle
                .bg(rgb(colors.active))
                .child(icon(Icon::Account, colors.soft_text)),
            Face::Letter { letter, username } => {
                let (ground, ink) = letter_colours(colors, username);
                circle
                    .bg(rgb(ground))
                    .text_color(rgb(ink))
                    .text_size(px(side * LETTER))
                    .line_height(px(side))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(letter.clone())
            }
            Face::Picture(picture) => {
                let image = frames::frame(Source::Picture(picture.id), self.pixels(), || {
                    picture.image.clone()
                });
                circle.child(
                    img(ImageSource::Render(image))
                        .size(px(side))
                        .rounded_full(),
                )
            }
        }
    }
}

/// The veil and ring over an avatar whose change is being sent.
fn veil(side: f32, colors: &Palette) -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size(px(side))
        .rounded_full()
        .border(theme::scaled(RING))
        .border_color(rgb(colors.accent))
        .bg(rgba((colors.background << 8) | 0x99))
        .flex()
        .items_center()
        .justify_center()
        .child(icon(Icon::Working, colors.text))
}

/// `logical` pixels on a display of `scale`, rounded to whole device pixels.
pub fn device_pixels(logical: f32, scale: f32) -> u32 {
    // At most a few hundred pixels: the cast can't overflow or go negative.
    (logical * scale).round().max(1.) as u32
}

/// The colours a letter avatar may have, in `palette`: mid-tones of the theme, so each reads
/// against the window and its letter reads on it.
pub fn grounds(palette: &Palette) -> [u32; 6] {
    [
        palette.accent,
        palette.walnut,
        palette.warning,
        palette.syntax.keyword,
        palette.syntax.type_name,
        palette.git.added,
    ]
}

/// The ground `username` picks in `palette`, and the letter's colour on it: the theme's text or
/// background, whichever stands out more.
pub fn letter_colours(palette: &Palette, username: &str) -> (u32, u32) {
    let grounds = grounds(palette);
    let ground = grounds[profile::colour_index(username, grounds.len())];
    let ink = [palette.text, palette.background]
        .into_iter()
        .max_by(|a, b| contrast(*a, ground).total_cmp(&contrast(*b, ground)))
        .unwrap_or(palette.text);
    (ground, ink)
}

/// The WCAG contrast ratio of two `0xRRGGBB` colours.
pub fn contrast(first: u32, second: u32) -> f32 {
    let (a, b) = (luminance(first), luminance(second));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn luminance(color: u32) -> f32 {
    let channel = |shift: u32| {
        let value = ((color >> shift) & 0xff) as f32 / 255.;
        if value <= 0.039_28 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}

#[cfg(test)]
mod tests;

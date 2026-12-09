// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:36.648333
//+ Revised: 	2026/11/30 03:59:36.648333
// -----------------------------------------------------------------------------

//! The avatar: the letter readable on every colour it can have in every theme, the picture
//! resampled to the exact device pixels at 100%, 150% and 200% for each of its three sizes, and
//! each face drawn at each size in a test window, in the light and the dark theme.

use super::{Avatar, Busy, Face, contrast, device_pixels, grounds, letter_colours};
use crate::theme::{self, palette};
use gpui::{IntoElement, ParentElement, Render, TestAppContext, Window, div};
use orin_account::Picture;
use orin_settings::{Appearance, Theme};

/// Where the avatar is drawn: the title bar, the Accounts menu, the account's card.
const SIZES: [f32; 3] = [20.0, 32.0, 72.0];

#[test]
fn unit_the_letter_reads_on_every_colour_in_every_theme() {
    for theme in Theme::ALL {
        let palette = palette(theme);
        for ground in grounds(palette) {
            let ink = [palette.text, palette.background]
                .into_iter()
                .max_by(|a, b| contrast(*a, ground).total_cmp(&contrast(*b, ground)))
                .unwrap();
            let ratio = contrast(ink, ground);
            assert!(
                ratio >= 4.5,
                "{theme:?}: {ink:06x} on {ground:06x} is {ratio:.2}:1"
            );
        }
        let (ground, ink) = letter_colours(palette, "orin_user");
        assert!(grounds(palette).contains(&ground));
        assert!(contrast(ink, ground) >= 4.5);
    }
}

#[test]
fn unit_contrast_follows_wcag() {
    assert!((contrast(0x000000, 0xffffff) - 21.0).abs() < 0.01);
    assert!((contrast(0x777777, 0x777777) - 1.0).abs() < 0.001);
}

#[test]
fn unit_each_size_covers_whole_device_pixels_at_every_scale() {
    for size in SIZES {
        for (scale, expected) in [(1.0, size), (1.5, size * 1.5), (2.0, size * 2.0)] {
            let avatar = Avatar {
                face: Face::SignedOut,
                size,
                scale,
                busy: Busy::No,
            };
            assert_eq!(
                avatar.pixels(),
                expected.round() as u32,
                "{size} at {scale}"
            );
        }
    }
    assert_eq!(device_pixels(0.1, 1.0), 1, "never nothing");
}

fn picture() -> Picture {
    let image = image::RgbaImage::from_pixel(256, 256, image::Rgba([30, 90, 200, 255]));
    Picture::new(Some(1), Vec::new(), image)
}

/// Every face at every size, sending and not.
struct Gallery(Picture);

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        let faces = [
            Face::SignedOut,
            Face::Letter {
                letter: "R".into(),
                username: "orin_user",
            },
            Face::Picture(&self.0),
        ];
        let mut gallery = div();
        let each = SIZES
            .into_iter()
            .flat_map(|size| [(size, Busy::No), (size, Busy::Sending)]);
        for (face, (size, busy)) in faces
            .iter()
            .flat_map(|face| each.clone().map(move |at| (face, at)))
        {
            let face = face.clone();
            gallery = gallery.child(
                Avatar {
                    face,
                    size,
                    scale: 1.5,
                    busy,
                }
                .into_element(),
            );
        }
        gallery
    }
}

#[gpui::test]
fn component_every_face_draws_at_every_size_in_light_and_dark(cx: &mut TestAppContext) {
    for theme in [Theme::Dark, Theme::Light] {
        theme::apply(&Appearance {
            theme,
            ..Appearance::default()
        });
        let (view, cx) = cx.add_window_view(|_, _| Gallery(picture()));
        cx.run_until_parked();
        cx.update(|window, cx| {
            window.refresh();
            view.update(cx, |_, cx| cx.notify());
        });
        cx.run_until_parked();
    }
    theme::apply(&Appearance::default());
}

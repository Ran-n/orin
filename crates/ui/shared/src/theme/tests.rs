// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:45.881184
//+ Revised: 	2026/11/29 18:09:38.286121
// -----------------------------------------------------------------------------

//! Tests for the palettes' contrast and the active appearance.

use super::palettes::GRUVBOX_DARK;
use super::*;
/// WCAG relative luminance of `0xRRGGBB`.
fn luminance(color: u32) -> f64 {
    let channel = |shift: u32| {
        let value = f64::from((color >> shift) & 0xff) / 255.0;
        if value <= 0.039_28 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}

fn contrast(foreground: u32, background: u32) -> f64 {
    let (a, b) = (luminance(foreground), luminance(background));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// WCAG's least contrast for text of a normal size, and for icons and large text.
const TEXT: f64 = 4.5;
const GLYPH: f64 = 3.0;

/// `color` is at least `least` against every one of `grounds`.
fn assert_reads(what: &str, color: u32, grounds: &[u32], least: f64) {
    for ground in grounds {
        let ratio = contrast(color, *ground);
        assert!(
            ratio >= least,
            "{what} {color:06x} on {ground:06x}: {ratio:.2}"
        );
    }
}

#[test]
fn regression_text_reads_on_every_ground_it_is_drawn_on() {
    // Muted text, errors, links and diffs were as low as 2.8:1 in some themes.
    for theme in Theme::ALL {
        let of = palette(theme);
        let surfaces = [of.background, of.panel, of.raised];
        assert_reads(&format!("{theme:?} text"), of.text, &surfaces, 7.0);
        for (name, color) in [("soft", of.soft_text), ("muted", of.muted)] {
            assert_reads(&format!("{theme:?} {name}"), color, &surfaces, TEXT);
            let states = [of.hover, of.active];
            assert_reads(&format!("{theme:?} {name} state"), color, &states, GLYPH);
        }
        let page = [of.background, of.panel];
        for (name, color, own) in [
            ("accent", of.accent, of.added_surface),
            ("error", of.error, of.removed_surface),
            ("error", of.error, of.error_surface),
            ("warning", of.warning, of.background),
            ("walnut", of.walnut, of.background),
        ] {
            assert_reads(&format!("{theme:?} {name}"), color, &page, TEXT);
            assert_reads(&format!("{theme:?} {name} own"), color, &[own], TEXT);
        }
        let filled = [of.accent, of.accent_hover, of.error];
        for ground in filled {
            assert_reads(&format!("{theme:?} button"), of.on_accent, &[ground], TEXT);
        }
        assert_reads(&format!("{theme:?} faint icon"), of.faint, &page, GLYPH);
    }
}

#[test]
fn unit_code_colours_stay_readable_in_the_editor_and_in_code_blocks() {
    use crate::markdown_view::code_grounds;
    use orin_syntax::Token;
    let tokens = [
        Token::Comment,
        Token::String,
        Token::Keyword,
        Token::Number,
        Token::Constant,
        Token::Function,
        Token::Type,
        Token::Variable,
        Token::Operator,
        Token::Tag,
        Token::Attribute,
        Token::Heading,
        Token::Link,
    ];
    for theme in Theme::ALL {
        let palette = palette(theme);
        let (block, inline) = code_grounds(palette, shade(theme));
        for token in tokens {
            let color = palette.syntax.color(token);
            let what = format!("{theme:?} {token:?}");
            assert_reads(&what, color, &[palette.background, block], TEXT);
        }
        let what = format!("{theme:?} inline code");
        assert_reads(&what, palette.walnut, &[inline], TEXT);
    }
}

#[test]
fn unit_git_colours_stay_readable_in_every_theme() {
    use orin_project::FileStatus;
    for theme in Theme::ALL {
        let palette = palette(theme);
        let surfaces = [palette.background, palette.panel];
        let mut colors = [
            FileStatus::Modified,
            FileStatus::Added,
            FileStatus::Untracked,
            FileStatus::Deleted,
            FileStatus::Renamed,
            FileStatus::Conflict,
        ]
        .map(|status| palette.git.color(status))
        .to_vec();
        colors.push(palette.git.ignored);
        for color in colors {
            let what = format!("{theme:?} Git");
            assert_reads(&what, color, &surfaces, TEXT);
            // On the selected row the reds dip, as VS Code's own do; still clearly legible.
            assert_reads(&what, color, &[palette.active], 2.5);
        }
        // Greyed means dimmer than an ordinary name, not one more colour.
        let ignored = palette.git.ignored;
        assert!(
            contrast(ignored, palette.panel) < contrast(palette.soft_text, palette.panel),
            "{theme:?} ignored is not dimmed"
        );
    }
}

#[test]
fn unit_file_icon_colours_stay_readable_in_the_explorer() {
    use crate::file_icons::{FileKind, FolderKind};
    for theme in Theme::ALL {
        let palette = palette(theme);
        for kind in FileKind::ALL {
            let color = kind.color(palette);
            for surface in [palette.panel, palette.background] {
                assert!(
                    contrast(color, surface) >= 3.0,
                    "{theme:?} {kind:?} {color:06x} on {surface:06x}"
                );
            }
        }
        for kind in FolderKind::ALL {
            let color = kind.color(palette);
            if kind == FolderKind::Output {
                // Deliberately dim, but never invisible.
                assert_ne!(color, palette.panel, "{theme:?}");
                assert!(
                    contrast(color, palette.panel) < contrast(palette.soft_text, palette.panel),
                    "{theme:?}"
                );
            } else {
                assert!(
                    contrast(color, palette.panel) >= 3.0,
                    "{theme:?} {kind:?} {color:06x}"
                );
            }
        }
    }
}

#[test]
fn unit_disabled_controls_look_dimmed_in_every_theme() {
    for theme in Theme::ALL {
        let palette = palette(theme);
        assert!(
            contrast(palette.disabled_text, palette.disabled_bg)
                < contrast(palette.text, palette.raised),
            "{theme:?}"
        );
        assert_ne!(palette.disabled_bg, palette.raised, "{theme:?}");
    }
}

#[test]
fn unit_dark_and_light_themes_match_their_names() {
    for theme in Theme::ALL {
        let dark = luminance(palette(theme).background) < 0.2;
        assert_eq!(dark, theme.is_dark(), "{theme:?}");
    }
    assert_eq!(Theme::default(), Theme::GruvboxDark);
    assert_eq!(GRUVBOX_DARK.background, 0x1d2021);
}

mod gruvbox;

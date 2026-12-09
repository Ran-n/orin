// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 18:09:38.102947
//+ Revised: 	2026/11/29 18:09:38.102947
// -----------------------------------------------------------------------------

//! Gruvbox Dark keeps the standard hard-contrast palette.

use super::super::Palette;
use super::super::palettes::GRUVBOX_DARK;

/// The original Gruvbox colours a hard-contrast dark port uses.
const STANDARD: [u32; 17] = [
    0x1d2021, 0x282828, 0x3c3836, 0x504945, 0x665c54, 0xebdbb2, 0xd5c4a1, 0xbdae93, 0xa89984,
    0x928374, 0xfb4934, 0xb8bb26, 0xfabd2f, 0x83a598, 0xd3869b, 0x8ec07c, 0xfe8019,
];

/// The surfaces, text, accents and status colours; the diff, error and disabled grounds and the
/// selection overlay are the named exceptions.
fn interface(p: &Palette) -> Vec<u32> {
    vec![
        p.background,
        p.panel,
        p.raised,
        p.hover,
        p.active,
        p.border,
        p.text,
        p.soft_text,
        p.muted,
        p.faint,
        p.accent,
        p.accent_hover,
        p.on_accent,
        p.walnut,
        p.error,
        p.warning,
        p.disabled_text,
        p.cursor >> 8,
    ]
}

fn code_and_git(p: &Palette) -> Vec<u32> {
    let (s, g) = (p.syntax, p.git);
    vec![
        s.comment,
        s.string,
        s.keyword,
        s.number,
        s.constant,
        s.function,
        s.type_name,
        s.variable,
        s.operator,
        s.tag,
        s.attribute,
        s.heading,
        s.link,
        g.modified,
        g.added,
        g.deleted,
        g.conflict,
        g.ignored,
    ]
}

#[test]
fn unit_gruvbox_dark_uses_the_standard_hard_palette() {
    let colours = [interface(&GRUVBOX_DARK), code_and_git(&GRUVBOX_DARK)].concat();
    for colour in colours {
        assert!(
            STANDARD.contains(&colour),
            "{colour:06x} is not a Gruvbox colour"
        );
    }
}

#[test]
fn unit_gruvbox_dark_panels_share_the_window_ground() {
    assert_eq!(GRUVBOX_DARK.panel, 0x1d2021);
    assert_eq!(GRUVBOX_DARK.background, 0x1d2021);
    assert_eq!(GRUVBOX_DARK.border, 0x3c3836);
}

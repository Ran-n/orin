// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:43.711683
//+ Revised: 	2026/11/24 07:49:24.184415
// -----------------------------------------------------------------------------

//! Preview colours, derived from the theme the way VS Code derives them from its own.

use crate::theme::{self, Palette, Shade};

const WHITE: u32 = 0xffffff;
const BLACK: u32 = 0x000000;
/// VS Code: rgba(255, 255, 255, 0.18) on dark themes, rgba(0, 0, 0, 0.18) on light ones.
const RULE_ALPHA: f32 = 0.18;
/// textCodeBlock.background: rgba(10, 10, 10, 0.4) dark, rgba(220, 220, 220, 0.4) light.
const CODE_BLOCK_DARK: u32 = 0x0a0a0a;
const CODE_BLOCK_LIGHT: u32 = 0xdcdcdc;
const CODE_BLOCK_ALPHA: f32 = 0.4;
/// textBlockQuote.background: rgba(127, 127, 127, 0.1); its border is the accent at 50%.
const QUOTE_GROUND: u32 = 0x7f7f7f;
const QUOTE_GROUND_ALPHA: f32 = 0.1;
const QUOTE_BAR_ALPHA: f32 = 0.5;
const INLINE_CODE_ALPHA: f32 = 0.1;

pub(super) struct PreviewColors {
    pub(super) text: u32,
    pub(super) rule: u32,
    pub(super) code_block: u32,
    pub(super) quote_ground: u32,
    pub(super) quote_bar: u32,
    pub(super) inline_code: u32,
    pub(super) inline_code_ground: u32,
    pub(super) link: u32,
    pub(super) muted: u32,
    pub(super) accent: u32,
}

/// `color` laid over `base` at `alpha` (0–1), as a solid colour.
pub(super) fn over(base: u32, color: u32, alpha: f32) -> u32 {
    let channel = |value: u32, shift: u32| ((value >> shift) & 0xff) as f32;
    [16, 8, 0].iter().fold(0, |mixed, &shift| {
        let blended = channel(base, shift) * (1. - alpha) + channel(color, shift) * alpha;
        mixed | ((blended.round() as u32).min(255) << shift)
    })
}

/// The colour code blocks are laid over: dark on a dark theme, light on a light one.
fn code_block_base(shade: Shade) -> u32 {
    match shade {
        Shade::Dark => CODE_BLOCK_DARK,
        Shade::Light => CODE_BLOCK_LIGHT,
    }
}

/// The ink rules and inline code are tinted with: white on a dark theme, black on a light one.
fn ink(shade: Shade) -> u32 {
    match shade {
        Shade::Dark => WHITE,
        Shade::Light => BLACK,
    }
}

/// What code blocks and inline code are drawn on in `palette`.
pub(crate) fn code_grounds(palette: &Palette, shade: Shade) -> (u32, u32) {
    let ground = palette.background;
    let block = over(ground, code_block_base(shade), CODE_BLOCK_ALPHA);
    (block, over(ground, ink(shade), INLINE_CODE_ALPHA))
}

pub(super) fn preview_colors() -> PreviewColors {
    let colors = theme::colors();
    let shade = theme::active_shade();
    let ground = colors.background;
    let ink = ink(shade);
    let (code_block, inline_code_ground) = code_grounds(colors, shade);
    PreviewColors {
        text: colors.text,
        rule: over(ground, ink, RULE_ALPHA),
        code_block,
        quote_ground: over(ground, QUOTE_GROUND, QUOTE_GROUND_ALPHA),
        quote_bar: over(ground, colors.accent, QUOTE_BAR_ALPHA),
        inline_code: colors.walnut,
        inline_code_ground,
        link: colors.syntax.link,
        muted: colors.muted,
        accent: colors.accent,
    }
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 21:40:33.298501
//+ Revised: 	2026/11/18 20:22:35.152118
// -----------------------------------------------------------------------------

//! The Breren logo, the original's shapes, in the colours for the active theme's background.
//!
//! The original (`assets/branding/breren-logo.svg`, copied unchanged from the Breren site) swaps
//! its colours with a `prefers-color-scheme` media query, which GPUI's SVG renderer ignores, so a
//! dark theme draws the copy that holds only the dark-background colours.

use crate::theme::Shade;

const LIGHT: &[u8] = include_bytes!("../../../../../assets/branding/breren-logo.svg");
const DARK: &[u8] = include_bytes!("../../../../../assets/branding/breren-logo-dark.svg");

const LIGHT_PATH: &str = "branding/breren-logo.svg";
const DARK_PATH: &str = "branding/breren-logo-dark.svg";

/// The asset path of the logo to draw on a background of `shade`.
pub fn breren_logo(shade: Shade) -> &'static str {
    match shade {
        Shade::Dark => DARK_PATH,
        Shade::Light => LIGHT_PATH,
    }
}

/// The logo files, by asset path.
pub(super) const FILES: [(&str, &[u8]); 2] = [(LIGHT_PATH, LIGHT), (DARK_PATH, DARK)];

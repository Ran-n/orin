// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:18:28.632476
//+ Revised: 	2026/11/24 07:50:24.756978
// -----------------------------------------------------------------------------

//! Orin's compact palettes, sizes, and typography.
//!
//! Gruvbox Dark (medium contrast) is the default palette. Orin's own palettes come from the
//! mascot: walnut and oak-leaf green as accents on near-neutral greys.
//!
//! The active appearance is process-wide, like the system theme: the workspace applies the saved
//! choice before every frame, and every view reads it through [`colors`], [`scaled`], and the
//! font functions.

mod elements;
mod palette;
mod palettes;
mod sizes;
#[cfg(test)]
mod tests;

pub use elements::{clipped, column, row};
pub use palette::{Palette, palette};
pub use sizes::*;

use gpui::{Pixels, SharedString, px};
use orin_settings::{Appearance, Theme};
use std::sync::{
    RwLock,
    atomic::{AtomicU8, AtomicU32, Ordering},
};

static THEME: AtomicU8 = AtomicU8::new(0);
static SCALE_BITS: AtomicU32 = AtomicU32::new(0x3f80_0000); // 1.0
static FONTS: RwLock<(Option<SharedString>, Option<SharedString>)> = RwLock::new((None, None));

/// Make `appearance` the one every view draws with from the next frame on.
pub fn apply(appearance: &Appearance) {
    let index = Theme::ALL
        .iter()
        .position(|theme| *theme == appearance.theme)
        .unwrap_or_default();
    THEME.store(index as u8, Ordering::Relaxed);
    SCALE_BITS.store(appearance.scale().to_bits(), Ordering::Relaxed);
    let chosen = (
        appearance.interface_font.clone().map(SharedString::from),
        appearance.code_font.clone().map(SharedString::from),
    );
    let mut fonts = FONTS.write().unwrap_or_else(|poison| poison.into_inner());
    if *fonts != chosen {
        *fonts = chosen;
    }
}

/// The active theme.
pub fn active_theme() -> Theme {
    Theme::ALL
        .get(usize::from(THEME.load(Ordering::Relaxed)))
        .copied()
        .unwrap_or_default()
}

/// Whether a background is dark or light, which picks the artwork and tints drawn on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shade {
    Dark,
    Light,
}

/// The shade of the active theme's background.
pub fn active_shade() -> Shade {
    shade(active_theme())
}

/// Whether `theme` is dark or light.
pub fn shade(theme: Theme) -> Shade {
    if theme.is_dark() {
        Shade::Dark
    } else {
        Shade::Light
    }
}

/// The palette of the active theme.
pub fn colors() -> &'static Palette {
    palette(active_theme())
}

/// The active text-size scale, 1.0 at the default size.
pub fn scale() -> f32 {
    f32::from_bits(SCALE_BITS.load(Ordering::Relaxed))
}

/// A design-size measurement (text, row, control, icon) at the active text size, in logical pixels.
pub fn metric(base: f32) -> f32 {
    base * scale()
}

/// [`metric`] as GPUI pixels.
pub fn scaled(base: f32) -> Pixels {
    px(metric(base))
}

/// The chosen interface font, or the system's.
pub fn interface_font() -> SharedString {
    FONTS
        .read()
        .unwrap_or_else(|poison| poison.into_inner())
        .0
        .clone()
        .unwrap_or_else(|| system_interface_font().into())
}

/// The chosen code font, or the system's monospace font.
pub fn code_font() -> SharedString {
    FONTS
        .read()
        .unwrap_or_else(|poison| poison.into_inner())
        .1
        .clone()
        .unwrap_or_else(|| system_code_font().into())
}

pub fn system_interface_font() -> &'static str {
    if cfg!(target_os = "windows") {
        "Segoe UI"
    } else if cfg!(target_os = "macos") {
        ".AppleSystemUIFont"
    } else {
        "DejaVu Sans"
    }
}

pub fn system_code_font() -> &'static str {
    if cfg!(target_os = "windows") {
        "Consolas"
    } else if cfg!(target_os = "macos") {
        "Menlo"
    } else {
        "DejaVu Sans Mono"
    }
}

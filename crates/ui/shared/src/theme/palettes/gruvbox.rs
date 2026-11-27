// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 12:27:38.595277
//+ Revised: 	2026/11/24 07:50:24.883598
// -----------------------------------------------------------------------------

//! The Gruvbox palettes, dark and light, at medium contrast.

use super::super::palette::{GitColors, Palette, SyntaxColors};

/// Gruvbox dark, medium contrast (bg0 `#282828`), by Pavel Pertsev (MIT).
pub const GRUVBOX_DARK: Palette = Palette {
    background: 0x282828,
    panel: 0x32302f,
    raised: 0x3c3836,
    hover: 0x45403d,
    active: 0x504945,
    border: 0x45403d,
    text: 0xebdbb2,
    soft_text: 0xd5c4a1,
    muted: 0xbdae93,
    faint: 0x928374,
    accent: 0xb8bb26,
    accent_hover: 0xc8cb3e,
    on_accent: 0x282828,
    walnut: 0xfabd2f,
    // Not a Gruvbox colour: its bright red (`fb4934`) is its lightest, at 4.3:1 on the window and
    // 3.8:1 on a panel. This is that red, light enough to read; keywords and deleted files too.
    error: 0xfc6857,
    error_surface: 0x44251f,
    added_surface: 0x343a1c,
    removed_surface: 0x44251f,
    warning: 0xfe8019,
    disabled_bg: 0x2e2c2b,
    disabled_text: 0x665c54,
    selection: 0x83a59840,
    cursor: 0xebdbb280,
    syntax: SyntaxColors {
        comment: 0xa89984,
        string: 0xb8bb26,
        keyword: 0xfc6857,
        number: 0xd3869b,
        constant: 0xd3869b,
        function: 0x8ec07c,
        type_name: 0xfabd2f,
        variable: 0x83a598,
        operator: 0xfe8019,
        tag: 0x83a598,
        attribute: 0xfabd2f,
        heading: 0xfe8019,
        link: 0x83a598,
    },
    git: GitColors {
        modified: 0xfabd2f,
        added: 0xb8bb26,
        deleted: 0xfc6857,
        conflict: 0xd3869b,
        ignored: 0xa89984,
    },
};

/// Gruvbox light, medium contrast (bg0 `#fbf1c7`).
pub const GRUVBOX_LIGHT: Palette = Palette {
    background: 0xfbf1c7,
    panel: 0xf2e5bc,
    raised: 0xf9f5d7,
    hover: 0xebdbb2,
    active: 0xd5c4a1,
    border: 0xd5c4a1,
    text: 0x3c3836,
    soft_text: 0x504945,
    muted: 0x665c54,
    faint: 0x7c6f64,
    // Not Gruvbox colours: its faded green (`79740e`, 4.3:1), yellow (`b57614`, 3.3:1) and aqua
    // (`427b58`, 4.4:1) are its darkest of those hues. `6a660c`, `82550e` and `3e7352` are those
    // three, dark enough to read here and on a panel.
    accent: 0x6a660c,
    accent_hover: 0x5a570a,
    on_accent: 0xfbf1c7,
    walnut: 0x82550e,
    error: 0x9d0006,
    error_surface: 0xf5d7c4,
    added_surface: 0xe4e4b8,
    removed_surface: 0xf5d7c4,
    warning: 0xaf3a03,
    disabled_bg: 0xefe3bc,
    disabled_text: 0xbdae93,
    selection: 0x07667830,
    cursor: 0x3c383666,
    syntax: SyntaxColors {
        comment: 0x665c54,
        string: 0x6a660c,
        keyword: 0x9d0006,
        number: 0x8f3f71,
        constant: 0x8f3f71,
        function: 0x3e7352,
        type_name: 0x82550e,
        variable: 0x076678,
        operator: 0xaf3a03,
        tag: 0x076678,
        attribute: 0x82550e,
        heading: 0xaf3a03,
        link: 0x076678,
    },
    git: GitColors {
        modified: 0x82550e,
        added: 0x6a660c,
        deleted: 0x9d0006,
        conflict: 0x8f3f71,
        ignored: 0x665c54,
    },
};

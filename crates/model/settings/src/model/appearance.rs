// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:47.863388
//+ Revised: 	2026/11/24 07:47:55.602994
// -----------------------------------------------------------------------------

//! How the interface looks: its theme, fonts, and text size.

use serde::{Deserialize, Serialize};

/// The interface colour themes. Gruvbox Dark (medium contrast) is the default.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    GruvboxDark,
    GruvboxLight,
    /// Orin's own dark theme, from the mascot's walnut and oak-leaf colours.
    Dark,
    Light,
}

impl Theme {
    pub const ALL: [Self; 4] = [
        Self::GruvboxDark,
        Self::GruvboxLight,
        Self::Dark,
        Self::Light,
    ];

    /// Stable identifier used by persisted files, the UI driver, and control ids.
    pub fn key(self) -> &'static str {
        match self {
            Self::GruvboxDark => "gruvbox_dark",
            Self::GruvboxLight => "gruvbox_light",
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::GruvboxDark => "Gruvbox Dark",
            Self::GruvboxLight => "Gruvbox Light",
            Self::Dark => "Orin Dark",
            Self::Light => "Orin Light",
        }
    }

    pub fn is_dark(self) -> bool {
        matches!(self, Self::GruvboxDark | Self::Dark)
    }
}

/// Personal look of the interface: colours, fonts, and the base text size everything scales with.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Appearance {
    #[serde(deserialize_with = "super::lenient::known")]
    pub theme: Theme,
    /// Interface text size in logical pixels; code, rows, and controls scale in proportion.
    pub text_size: f32,
    /// Font family for the interface; `None` uses the system's interface font.
    pub interface_font: Option<String>,
    /// Font family for code, the terminal, and code blocks; `None` uses the system's monospace font.
    pub code_font: Option<String>,
}

impl Appearance {
    pub const DEFAULT_TEXT_SIZE: f32 = 13.0;
    pub const MIN_TEXT_SIZE: f32 = 10.0;
    pub const MAX_TEXT_SIZE: f32 = 20.0;
    /// Longest font family name accepted from the settings file.
    pub const MAX_FONT_NAME: usize = 256;

    /// How much larger than the default design everything is drawn.
    pub fn scale(&self) -> f32 {
        self.text_size / Self::DEFAULT_TEXT_SIZE
    }

    /// The text size one step larger or smaller, kept within the supported range.
    pub fn step_text_size(&mut self, steps: f32) {
        self.text_size =
            (self.text_size.round() + steps).clamp(Self::MIN_TEXT_SIZE, Self::MAX_TEXT_SIZE);
    }
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            text_size: Self::DEFAULT_TEXT_SIZE,
            interface_font: None,
            code_font: None,
        }
    }
}

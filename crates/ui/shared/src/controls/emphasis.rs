/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:40.553014
+ Revised: 	2026/12/02 16:35:30.432800
*/

//! How much a control stands out, and the colours that says it with.

use super::Availability;
use crate::theme;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Emphasis {
    /// Neutral control on a panel.
    Normal,
    /// The one main action in its area.
    Primary,
    /// The current choice in a group (a selected tab or mode).
    Selected,
    /// An icon-only toolbar control: no fill until hovered.
    Ghost,
    /// An action that stops something under way, such as an agent's turn.
    Danger,
    /// A neutral control whose action deletes something: its label is in the danger colour.
    Destructive,
}

impl Emphasis {
    /// Background (none for a ghost), foreground, and hover background.
    pub(super) fn colors(self, availability: Availability) -> (Option<u32>, u32, u32) {
        let colors = theme::colors();
        match (availability, self) {
            // A disabled ghost stays unfilled; its dimmed glyph marks it unavailable.
            (Availability::Disabled, Self::Ghost) => {
                (None, colors.disabled_text, colors.disabled_bg)
            }
            (Availability::Disabled, _) => (
                Some(colors.disabled_bg),
                colors.disabled_text,
                colors.disabled_bg,
            ),
            (Availability::Enabled, Self::Primary) => {
                (Some(colors.accent), colors.on_accent, colors.accent_hover)
            }
            (Availability::Enabled, Self::Selected) => {
                (Some(colors.active), colors.text, colors.active)
            }
            (Availability::Enabled, Self::Normal) => {
                (Some(colors.raised), colors.text, colors.hover)
            }
            (Availability::Enabled, Self::Ghost) => (None, colors.soft_text, colors.hover),
            (Availability::Enabled, Self::Danger) => {
                (Some(colors.error), colors.on_accent, colors.error)
            }
            (Availability::Enabled, Self::Destructive) => {
                (Some(colors.raised), colors.error, colors.hover)
            }
        }
    }

    /// The colour of text and icons on a control of this emphasis.
    pub(super) fn foreground(self, availability: Availability) -> u32 {
        self.colors(availability).1
    }
}

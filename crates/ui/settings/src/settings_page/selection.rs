// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 20:53:07.503440
//+ Revised: 	2026/11/18 20:53:07.503440
// -----------------------------------------------------------------------------

//! Whether a card or a row is the one chosen on the page, which highlights it.

/// Whether a card or a row is the chosen one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Selection {
    Selected,
    Unselected,
}

impl Selection {
    pub(super) fn is_selected(self) -> bool {
        self == Self::Selected
    }
}

/// A condition such as "this is the chosen theme" reads as whether it is selected.
impl From<bool> for Selection {
    fn from(selected: bool) -> Self {
        if selected {
            Self::Selected
        } else {
            Self::Unselected
        }
    }
}

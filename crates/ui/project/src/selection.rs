// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 20:53:06.911449
//+ Revised: 	2026/11/18 20:53:06.911449
// -----------------------------------------------------------------------------

//! Whether a row is the one chosen in its list, which highlights it.

/// Whether a row is the chosen one in its list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Selection {
    Selected,
    Unselected,
}

impl Selection {
    pub(crate) fn is_selected(self) -> bool {
        self == Self::Selected
    }
}

/// A condition such as "this is the chosen file" reads as whether the row is selected.
impl From<bool> for Selection {
    fn from(selected: bool) -> Self {
        if selected {
            Self::Selected
        } else {
            Self::Unselected
        }
    }
}

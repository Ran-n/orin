// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 19:59:10.451115
//+ Revised: 	2026/11/24 07:49:08.053571
// -----------------------------------------------------------------------------

//! The directions the caret and the find bar move in, and the sides the caret sits on.

/// Where a wrapped line breaks, one offset both ends a drawn row and starts the next: the side the
/// caret is drawn on there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WrapSide {
    /// At the end of the earlier row, where typing and most moves leave it.
    #[default]
    RowEnd,
    /// At the start of the next row, where Home, a click, or moving up or down put it.
    RowStart,
}

/// Which end of the selection the caret is: the end that moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CaretEnd {
    Start,
    #[default]
    End,
}

impl CaretEnd {
    /// The caret's end of a selection from `anchor` to `caret`.
    pub fn of(caret: usize, anchor: usize) -> Self {
        if caret < anchor {
            Self::Start
        } else {
            Self::End
        }
    }
}

/// A move one row or page up or down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vertical {
    Up,
    Down,
}

/// A step through the find bar's matches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Next,
    Previous,
}

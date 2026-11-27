// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 23:43:24.057036
//+ Revised: 	2026/11/23 23:43:24.057036
// -----------------------------------------------------------------------------

//! The mark on the row the arrow keys are on, in the tree and the changed files.

use crate::theme;
use gpui::{Div, div, prelude::*, rgb};

/// The ring around the row, drawn over it so that nothing moves.
pub(crate) fn cursor_ring() -> Div {
    div()
        .absolute()
        .inset_0()
        .border_2()
        .border_color(rgb(theme::colors().accent))
}

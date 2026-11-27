// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:15:11.499749
//+ Revised: 	2026/11/26 15:30:44.143134
// -----------------------------------------------------------------------------

//! Lines of a conversation that open and fold when pressed, by mouse or keyboard.

use crate::{
    agent_view::AgentView,
    controls::{RING, pressable_once},
    theme,
};
use gpui::{Context, Div, Stateful, Window, prelude::*, px, rgb};
use std::rc::Rc;

/// `line`, which opens or folds `id` when pressed. The rest of a double click does nothing, or the
/// line would open and fold again.
pub fn fold_line(line: Stateful<Div>, id: String, cx: &Context<AgentView>) -> Stateful<Div> {
    let press = Rc::new(
        move |view: &mut AgentView, _: &mut Window, cx: &mut Context<AgentView>| {
            view.toggle_open(&id, cx);
        },
    );
    let ring = theme::colors().text;
    // The ring lies outside the line: inside it, it would move the text the keyboard reaches.
    pressable_once(line, ring, cx, press)
        .focus(move |style| style.border_2().border_color(rgb(ring)).m(px(-RING)))
}

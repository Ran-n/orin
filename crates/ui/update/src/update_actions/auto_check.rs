/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 12:49:02.285464
+ Revised: 	2026/12/27 02:22:18.254070
*/

//! Settings › Updates: the checkbox that turns automatic checks on and off, and the words that
//! say what it does. Shown by the Updates section, which owns its place on the page.

use crate::controls::{ControlSpec, Controls, Tick, checkbox_with_help};
use gpui::{AnyElement, Context, prelude::*};
use orin_update::target::release_target;

/// What the automatic-checks checkbox shows: the setting, and whether the window is closing.
#[derive(Clone, Copy, Debug)]
pub(super) struct AutoCheckState {
    /// Automatic checks are on in the settings.
    pub automatic: bool,
    pub closing: bool,
}

impl AutoCheckState {
    /// Usable only in a released build, and not while the window closes.
    fn enabled(self) -> bool {
        released() && !self.closing
    }

    /// A ticked box while checks are on in a released build, an empty one otherwise.
    fn tick(self) -> Tick {
        Tick::from(self.automatic && released())
    }
}

/// This build has releases to check for: a source build has none.
fn released() -> bool {
    release_target().is_some()
}

/// "Check for updates automatically", switched by `toggle` in the view `T` that shows it.
pub(super) fn automatic_checks_setting<T: 'static>(
    state: AutoCheckState,
    controls: &Controls,
    cx: &Context<T>,
    toggle: impl Fn(&mut T, &mut Context<T>) + 'static,
) -> AnyElement {
    let checkbox = automatic_checkbox(state, controls, cx, toggle);
    checkbox_with_help(
        checkbox,
        "At every start, and each hour while it is open, Orin asks GitHub and GitLab for its \
         newest release. Nothing about you or your projects is sent. Off means Orin only checks when you press Check now.",
        Vec::new(),
    )
    .into_any_element()
}

/// The checkbox for automatic checks: usable only in a released build, and ticked while on.
fn automatic_checkbox<T: 'static>(
    state: AutoCheckState,
    controls: &Controls,
    cx: &Context<T>,
    toggle: impl Fn(&mut T, &mut Context<T>) + 'static,
) -> AnyElement {
    ControlSpec::new("update-auto", controls, cx)
        .enabled(state.enabled())
        .checkbox(
            state.tick(),
            "Check for updates automatically",
            move |view, _, cx| toggle(view, cx),
        )
}

#[cfg(test)]
mod tests {
    use super::{AutoCheckState, Tick, released};

    #[test]
    fn regression_a_source_build_shows_automatic_checks_unticked() {
        // The switch was disabled but ticked, as if checks ran in a build that has none to run.
        let state = AutoCheckState {
            automatic: true,
            closing: false,
        };
        assert_eq!(state.tick() == Tick::On, released());
    }
}

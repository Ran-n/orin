// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 12:49:02.285464
//+ Revised: 	2026/11/26 15:30:45.794535
// -----------------------------------------------------------------------------

//! Settings › Updates: the switch that turns automatic checks on and off, and the words that
//! say what it does. Shown by the Updates section, which owns its place on the page.

use crate::{
    assets::Icon,
    controls::{ControlSpec, Controls, Emphasis},
    widgets::setting,
};
use gpui::{AnyElement, Context, div, prelude::*};
use orin_update::target::release_target;

/// What the automatic-checks switch shows: the setting, and whether the window is closing.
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

    /// The switch is selected while checks are on in a released build.
    fn emphasis(self) -> Emphasis {
        if self.automatic && released() {
            Emphasis::Selected
        } else {
            Emphasis::Normal
        }
    }

    /// A ticked box while checks are on in a released build, an empty one otherwise.
    fn icon(self) -> Icon {
        if self.automatic && released() {
            Icon::Checked
        } else {
            Icon::Unchecked
        }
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
    let switch = automatic_switch(state, controls, cx, toggle);
    setting(
        "Check for updates automatically",
        "Once a day, Orin asks GitHub and GitLab for its newest release. Nothing about you or \
         your projects is sent. Off means Orin only checks when you press Check now.",
        div().flex().child(switch).into_any_element(),
    )
}

/// The on/off switch for automatic checks: usable only in a released build, and selected while on.
fn automatic_switch<T: 'static>(
    state: AutoCheckState,
    controls: &Controls,
    cx: &Context<T>,
    toggle: impl Fn(&mut T, &mut Context<T>) + 'static,
) -> AnyElement {
    ControlSpec::new("update-auto", controls, cx)
        .enabled(state.enabled())
        .emphasis(state.emphasis())
        .tooltip("Check for updates automatically")
        .icon_text(
            state.icon(),
            "Check for updates automatically",
            move |view, _, cx| toggle(view, cx),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{AutoCheckState, Icon, released};

    #[test]
    fn regression_a_source_build_shows_automatic_checks_unticked() {
        // The switch was disabled but ticked, as if checks ran in a build that has none to run.
        let state = AutoCheckState {
            automatic: true,
            closing: false,
        };
        let ticked = matches!(state.icon(), Icon::Checked);
        assert_eq!(ticked, released());
    }
}

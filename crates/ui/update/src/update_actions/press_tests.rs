// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 18:58:37.875723
//+ Revised: 	2026/11/26 15:30:45.906516
// -----------------------------------------------------------------------------

//! Which presses of a double click act on the update banner's buttons.

use super::{
    AutomaticChecks, Downloading, UpdateBar,
    bar_tests::{automatic, available},
};
use crate::shared::Shared;
use gpui::{
    AppContext, Entity, Modifiers, MouseButton, MouseDownEvent, TestAppContext, VisualTestContext,
    point, px,
};
use orin_settings::WorkspaceSettings;
use semver::Version;

fn drawn_bar(cx: &mut TestAppContext) -> (Entity<UpdateBar>, &mut VisualTestContext) {
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let (sender, _receiver) = crate::events::channel();
    cx.add_window_view(|_, _| {
        UpdateBar::new(AutomaticChecks::Never, shared, Default::default(), sender)
    })
}

/// Presses the button `id`, as the `click_count`th press of a quick series.
fn press(bar: &Entity<UpdateBar>, id: &str, click_count: usize, cx: &mut VisualTestContext) {
    let drawn = bar.read_with(cx, |bar, _| bar.controls.borrow()[id].clone());
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: point(px(drawn.x + 4.), px(drawn.y + 4.)),
        modifiers: Modifiers::none(),
        click_count,
        first_mouse: false,
    });
}

#[gpui::test]
fn regression_a_double_click_on_update_does_not_cancel_it(cx: &mut TestAppContext) {
    // Cancel takes the button's place, so the second press stopped the download, silently.
    let (bar, cx) = drawn_bar(cx);
    bar.update(cx, |bar, cx| {
        bar.state.downloading = Some(Downloading {
            version: Version::new(9, 0, 0),
            page: String::new(),
            read: 0,
            total: None,
        });
        cx.notify();
    });
    cx.run_until_parked();
    press(&bar, "update-cancel", 2, cx);
    bar.read_with(cx, |bar, _| assert!(bar.state.cancel.possible()));
    press(&bar, "update-cancel", 1, cx);
    bar.read_with(cx, |bar, _| assert!(bar.state.cancel.requested()));
}

#[gpui::test]
fn regression_a_double_click_elsewhere_does_not_hide_the_offer(cx: &mut TestAppContext) {
    // Closing the banner above moves this one under the pointer, and the second press hid it
    // until Orin starts again.
    let (bar, cx) = drawn_bar(cx);
    bar.update(cx, |bar, cx| {
        bar.update_checked(automatic(available("9.1.0"), 7), cx)
    });
    cx.run_until_parked();
    press(&bar, "update-dismiss", 2, cx);
    bar.read_with(cx, |bar, _| assert!(bar.visible()));
    press(&bar, "update-dismiss", 1, cx);
    bar.read_with(cx, |bar, _| assert!(!bar.visible()));
}

#[gpui::test]
fn regression_a_double_click_on_skip_skips_once(cx: &mut TestAppContext) {
    // Skipping takes the banner away, so the second press landed on whatever moved under it.
    let (bar, cx) = drawn_bar(cx);
    bar.update(cx, |bar, cx| {
        bar.update_checked(automatic(available("9.1.0"), 7), cx)
    });
    cx.run_until_parked();
    press(&bar, "update-skip", 2, cx);
    bar.read_with(cx, |bar, _| {
        assert!(bar.visible(), "the repeat press did nothing")
    });
    press(&bar, "update-skip", 1, cx);
    bar.read_with(cx, |bar, _| assert!(!bar.visible()));
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 04:58:45.920628
//+ Revised: 	2026/11/24 07:51:58.570720
// -----------------------------------------------------------------------------

//! A settings save the workers refuse: it waits one save delay before it is tried again, and no
//! banner says the workers are busy until the refusal has lasted.

use super::open;
use crate::{shared::SharedAccess, workspace::saving::SAVE_DELAY};
use gpui::TestAppContext;
use orin_settings::WorkspaceSettings;
use std::{
    thread,
    time::{Duration, Instant},
};

#[gpui::test]
fn regression_a_refused_save_waits_one_save_delay_and_shows_no_banner_yet(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    view.update(cx, |workspace, cx| {
        workspace.edit_settings(cx, |settings| settings.markdown_preview = true);
    });
    // The save waits until the edits have been quiet for a save delay; this window has no workers.
    thread::sleep(SAVE_DELAY + Duration::from_millis(100));
    view.update(cx, |workspace, cx| {
        workspace.save_if_ready(cx);
        assert!(
            workspace.settings_saves.retry.waiting(Instant::now()),
            "refused, so it waits"
        );
        assert_eq!(
            workspace.tick_interval(cx),
            SAVE_DELAY,
            "the tick waits too"
        );
        assert_eq!(
            workspace.error(cx),
            None,
            "no busy banner for a brief refusal"
        );
        assert!(
            workspace.shared.read(cx).dirty.is_some(),
            "the edits are kept"
        );
    });
}

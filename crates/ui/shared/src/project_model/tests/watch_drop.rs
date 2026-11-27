// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 22:50:39.065419
//+ Revised: 	2026/11/26 22:50:39.065419
// -----------------------------------------------------------------------------

//! The watcher of a folder left: dropped off the UI thread, however busy the workers are.

use super::*;
use orin_project::ProjectWatch;

#[gpui::test]
fn regression_a_spare_watcher_is_dropped_without_a_busy_banner(cx: &mut TestAppContext) {
    // With no worker to take it, it was dropped here and the banner said the workers were gone.
    let (model, shared) = model(cx);
    let (old, new) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    model.update(cx, |model, cx| {
        model.watch = Some(ProjectWatch::new(old.path()).unwrap());
        model.replace_watch(ProjectWatch::new(new.path()), cx);
    });
    assert_eq!(banner_and_folders(&shared, cx).0, None);
}

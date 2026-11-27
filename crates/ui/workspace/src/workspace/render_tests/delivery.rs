// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 04:58:46.341125
//+ Revised: 	2026/11/24 04:58:46.341125
// -----------------------------------------------------------------------------

//! Finished operations reach the component that asked for them: a result for Workbench's second
//! editor group lands in that group's view and nowhere else.

use super::open;
use gpui::TestAppContext;
use orin_settings::WorkspaceSettings;

#[gpui::test]
fn regression_a_diff_for_the_second_group_lands_in_that_group_only(cx: &mut TestAppContext) {
    let (view, cx, _store) = open(WorkspaceSettings::default(), cx);
    view.update(cx, |workspace, cx| {
        workspace.group_diff_loaded(1, Ok("+second group".to_owned()), cx);
        assert_eq!(&*workspace.code_view_2.read(cx).content, "+second group");
        assert_ne!(&*workspace.code_view.read(cx).content, "+second group");
    });
}

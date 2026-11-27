// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 10:05:00.000000
//+ Revised: 	2026/11/18 20:53:06.806891
// -----------------------------------------------------------------------------

//! The open project's components: the project model, the two editor groups, the tree and the
//! changes, which all read the same project model.

use super::ProjectViews;
use crate::workspace::assembly::Base;
use crate::{
    changes::ChangesView, code_view::CodeView, explorer::Explorer, project_model::ProjectModel,
    workspace::Workspace,
};
use gpui::{AppContext, Context, Entity};

pub(super) fn build(base: &Base, cx: &mut Context<Workspace>) -> ProjectViews {
    let project_model = cx.new(|_| ProjectModel::new(base.shared.clone(), base.sender.clone()));
    let (code_view, code_view_2) = code_views(base, &project_model, cx);
    let explorer = cx.new(|cx| {
        Explorer::new(
            base.shared.clone(),
            base.controls.clone(),
            project_model.clone(),
            cx,
        )
    });
    let changes = changes(base, &project_model, cx);
    ProjectViews {
        project_model,
        code_view,
        code_view_2,
        explorer,
        changes,
    }
}

/// The two editor groups share one project model; the second one is group 1.
fn code_views(
    base: &Base,
    project_model: &Entity<ProjectModel>,
    cx: &mut Context<Workspace>,
) -> (Entity<CodeView>, Entity<CodeView>) {
    let code_view = cx.new(|cx| code_view_in(base, project_model, cx));
    let code_view_2 = cx.new(|cx| code_view_in(base, project_model, cx).in_group(1));
    (code_view, code_view_2)
}

fn code_view_in(
    base: &Base,
    project_model: &Entity<ProjectModel>,
    cx: &mut Context<CodeView>,
) -> CodeView {
    let parts = (
        base.shared.clone(),
        base.controls.clone(),
        base.sender.clone(),
    );
    CodeView::new(parts, project_model.clone(), cx)
}

fn changes(
    base: &Base,
    project_model: &Entity<ProjectModel>,
    cx: &mut Context<Workspace>,
) -> Entity<ChangesView> {
    cx.new(|cx| {
        let parts = (
            base.shared.clone(),
            base.controls.clone(),
            base.sender.clone(),
        );
        ChangesView::new(parts, project_model.clone(), cx)
    })
}

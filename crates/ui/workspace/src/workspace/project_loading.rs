// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:44.708368
//+ Revised: 	2026/11/25 19:51:11.949383
// -----------------------------------------------------------------------------

//! Reading the open project again: its tree, the agents on offer, and the open file.

use crate::{
    agent_list::AgentList, code_view::CodeView, project_model::ProjectModel, workspace::Workspace,
};
use gpui::Context;

impl Workspace {
    pub fn refresh_project(&mut self, cx: &mut Context<Self>) {
        self.project_model.update(cx, ProjectModel::reload_tree);
        self.agent_list.update(cx, AgentList::refresh_providers);
        for code in self.code_views().map(gpui::Entity::clone) {
            code.update(cx, CodeView::refresh);
        }
    }
}

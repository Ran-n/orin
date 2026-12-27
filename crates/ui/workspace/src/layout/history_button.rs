/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:38:33.065701
+ Revised: 	2026/12/27 04:09:32.181204
*/

//! The history button beside + New agent, in the agents region, the Workbench agents column and
//! Mission control's tab strip: it opens the menu of the project's past sessions under it.

use crate::{
    assets::Icon,
    controls::{ControlSpec, Emphasis},
    menus::{Menu, MenuPress},
    shared::SharedAccess,
    texts::tabs as texts,
    workspace::Workspace,
};
use gpui::{AnyElement, Context};

/// The button's control id in the agents region, which the menu hangs from.
pub const HISTORY_ID: &str = "agent-history";
/// In the side bar's Agents view.
pub const HISTORY_VIEW_ID: &str = "agent-history-view";
/// In the Workbench agents column.
pub const WORKBENCH_HISTORY_ID: &str = "workbench-agent-history";
/// In Mission control's tab strip.
pub const MISSION_HISTORY_ID: &str = "mission-agent-history";

impl Workspace {
    /// The button, drawn with the control id `id`; off without an open project.
    pub(super) fn history_button(&self, id: &'static str, cx: &Context<Self>) -> AnyElement {
        let open = self.agent_list.read(cx).has_project();
        ControlSpec::new(id, &self.controls, cx)
            .enabled(open && !self.closing(cx))
            .emphasis(Emphasis::Ghost)
            .tooltip(texts::past_sessions())
            .icon(Icon::History, move |view, window, cx| {
                view.toggle_menu(MenuPress::new(Menu::History, id), window, cx)
            })
    }
}

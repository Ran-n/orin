// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:18.859737
//+ Revised: 	2026/11/24 07:50:50.475152
// -----------------------------------------------------------------------------

//! The agents region's + New agent menu: one entry per agent, and the way to set them up.

use super::entry::{Entry, Item};
use crate::{agent_list::provider_id, shared::SharedAccess, workspace::Workspace};
use gpui::App;
use orin_agents::Provider;
use orin_settings::SettingsSection;

/// Starts one agent in a new session.
fn launch_item(provider: Provider) -> Item {
    Item::new(
        format!("new-agent-{}", provider_id(provider)),
        provider.label(),
        move |view, _, cx| {
            view.agent_list
                .update(cx, |list, cx| list.launch(provider, cx))
        },
    )
}

impl Workspace {
    pub(super) fn new_agent_entries(&self, cx: &App) -> Vec<Entry> {
        let list = self.agent_list.read(cx);
        let mut entries: Vec<Entry> = list
            .providers
            .iter()
            .map(|(provider, _)| {
                let block = list.launch_block(*provider, cx);
                let item = launch_item(*provider).enabled(block.is_none());
                Entry::Item(item.tooltip(block))
            })
            .collect();
        entries.extend([Entry::Separator, Entry::Item(self.setup_item(cx))]);
        entries
    }

    /// Opens the Accounts settings, where agents are set up.
    fn setup_item(&self, cx: &App) -> Item {
        Item::new("new-agent-setup", "Set up agents…", |view, window, cx| {
            view.open_settings(SettingsSection::Accounts, window, cx)
        })
        .enabled(!self.closing(cx))
    }
}

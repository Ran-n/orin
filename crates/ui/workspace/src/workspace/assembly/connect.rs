// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 10:05:00.000000
//+ Revised: 	2026/11/25 21:18:36.558680
// -----------------------------------------------------------------------------

//! Subscribing the window to each component: redraws first, then the events the components emit.

use super::Components;
use crate::workspace::Workspace;
use crate::{
    agent_list::AgentList, changes::ChangesEvent, code_view::ConflictOver, explorer::ExplorerEvent,
    settings_page::SettingsPageEvent, terminal_panel::TerminalEvent,
};
use gpui::{Context, Window};
use orin_settings::{RegionId, ReviewTab, SettingsSection};

impl Workspace {
    /// Redraw on every component's change, and answer what the components ask for.
    pub(super) fn connect(components: &Components, window: &mut Window, cx: &mut Context<Self>) {
        Self::keep_the_keyboard(window, cx);
        Self::connect_redraws(components, cx);
        Self::connect_code_views(components, cx);
        Self::connect_agent_list(components, cx);
        Self::connect_panels(components, cx);
        Self::connect_explorer_and_changes(components, cx);
        Self::connect_terminal(components, cx);
        Self::connect_agent_list_and_accounts(components, window, cx);
        Self::connect_settings_page(components, cx);
    }

    /// Shortcuts reach the window only through something that has the keyboard, so when what had
    /// it is no longer drawn (a closed terminal, a hidden region), the window takes it.
    fn keep_the_keyboard(window: &mut Window, cx: &mut Context<Self>) {
        cx.on_focus_lost(window, Self::take_lost_keyboard).detach();
    }

    fn connect_redraws(components: &Components, cx: &mut Context<Self>) {
        cx.observe(&components.update_bar, |_, _, cx| cx.notify())
            .detach();
        cx.observe(&components.terminal, |_, _, cx| cx.notify())
            .detach();
        cx.observe(&components.project_model, |_, _, cx| cx.notify())
            .detach();
    }

    fn connect_code_views(components: &Components, cx: &mut Context<Self>) {
        let (first, second) = (&components.code_view, &components.code_view_2);
        for (code, other) in [(first, second), (second, first)] {
            cx.observe(code, |view, _, cx| {
                view.release_saved_edits(cx);
                cx.notify()
            })
            .detach();
            let other = other.clone();
            cx.subscribe(code, move |_, _, _: &ConflictOver, cx| {
                other.update(cx, |other, cx| other.repeat_conflict(cx));
            })
            .detach();
        }
    }

    fn connect_agent_list(components: &Components, cx: &mut Context<Self>) {
        cx.observe(&components.agent_list, |view, _, cx| {
            view.sync_selected_agent(cx);
            view.follow_editor_tabs(cx);
            view.sync_tiles(cx);
            view.follow_mission_tabs(cx);
            view.release_finished_agents(cx);
            cx.notify()
        })
        .detach();
    }

    fn connect_panels(components: &Components, cx: &mut Context<Self>) {
        cx.observe(&components.settings_page, |_, _, cx| cx.notify())
            .detach();
        cx.observe(&components.changes, |_, _, cx| cx.notify())
            .detach();
    }

    fn connect_explorer_and_changes(components: &Components, cx: &mut Context<Self>) {
        cx.subscribe(&components.explorer, |view, _, event, cx| match event {
            ExplorerEvent::Open(path) => {
                // Browsing Files counts as picking it, so Changes no longer opens over it by itself.
                view.pick_review_tab(ReviewTab::Files, cx);
                view.select_file(path.clone(), cx);
            }
        })
        .detach();
        cx.subscribe(&components.changes, |view, _, event, cx| match event {
            ChangesEvent::Open(path) => view.select_file(path.clone(), cx),
        })
        .detach();
    }

    fn connect_terminal(components: &Components, cx: &mut Context<Self>) {
        cx.subscribe(&components.terminal, |view, _, event, cx| match event {
            TerminalEvent::Shown => {
                view.show_region(RegionId::Terminal, cx);
            }
        })
        .detach();
    }

    fn connect_agent_list_and_accounts(
        components: &Components,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.subscribe_in(
            &components.agent_list,
            window,
            |view, _, event, window, cx| view.agent_list_event(event, window, cx),
        )
        .detach();
        cx.subscribe_in(
            &components.update_bar,
            window,
            |view, _, event, window, cx| view.update_bar_event(event, window, cx),
        )
        .detach();
        cx.subscribe_in(
            &components.accounts,
            window,
            |view, _, event, window, cx| view.accounts_event(event, window, cx),
        )
        .detach();
    }

    fn connect_settings_page(components: &Components, cx: &mut Context<Self>) {
        cx.subscribe(
            &components.settings_page,
            |view, _, event, cx| match event {
                SettingsPageEvent::Opened(SettingsSection::Accounts) => {
                    view.agent_list.update(cx, AgentList::check_accounts_once)
                }
                SettingsPageEvent::Opened(_) => {}
            },
        )
        .detach();
    }
}

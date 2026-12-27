/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/15 21:40:55.249234
+ Revised: 	2026/12/27 04:09:35.861787
*/

//! Settings › Layout: a card per layout, the chosen layout's options, and putting its regions
//! back as they were.

use super::setting;
use crate::shared::SharedAccess;
use crate::{
    assets::Icon,
    controls::{ControlSpec, Emphasis},
    keymap,
    settings_page::SettingsPage,
    texts::layout as texts,
    theme,
};
use gpui::{AnyElement, Context, div, prelude::*};
use orin_settings::{AgentsPlacement, LayoutKind, TerminalDock};

/// One button of a choice: the value it chooses, its element id and the text of its label.
#[derive(Clone, Copy)]
struct Choice<T> {
    value: T,
    id: &'static str,
    label: fn() -> &'static str,
}

/// The dock choices, as the buttons name them.
const DOCKS: [Choice<TerminalDock>; 2] = [
    Choice {
        value: TerminalDock::Bottom,
        id: "terminal-dock-bottom",
        label: texts::dock_bottom,
    },
    Choice {
        value: TerminalDock::Column,
        id: "terminal-dock-column",
        label: texts::dock_column,
    },
];
const PLACEMENTS: [Choice<AgentsPlacement>; 2] = [
    Choice {
        value: AgentsPlacement::Column,
        id: "agents-as-column",
        label: texts::agents_column,
    },
    Choice {
        value: AgentsPlacement::EditorTabs,
        id: "agents-as-editor-tabs",
        label: texts::agents_tabs,
    },
];

impl SettingsPage {
    pub(super) fn layout_settings(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        // Not `theme::row`, which centres: the cards stretch to one height.
        let cards = div()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(LayoutKind::ALL.map(|kind| self.layout_card(kind, cx)));
        let mut rows = vec![setting(
            texts::layout(),
            texts::layout_help(),
            cards.into_any_element(),
        )];
        if self.settings(cx).layout.kind == LayoutKind::Workbench {
            rows.push(self.placement_setting(cx));
        }
        rows.push(self.dock_setting(cx));
        rows.push(self.reset_setting(cx));
        rows
    }

    fn placement_setting(&self, cx: &Context<Self>) -> AnyElement {
        setting(
            texts::agents_as(),
            texts::agents_as_help(),
            theme::row()
                .gap_1()
                .children(PLACEMENTS.map(|choice| self.placement_button(choice, cx)))
                .into_any_element(),
        )
    }

    fn dock_setting(&self, cx: &Context<Self>) -> AnyElement {
        setting(
            texts::terminal_docks(),
            keymap::with_keys(texts::terminal_docks_help(), "toggle_terminal", cx),
            theme::row()
                .gap_1()
                .children(DOCKS.map(|choice| self.dock_button(choice, cx)))
                .into_any_element(),
        )
    }

    fn reset_setting(&self, cx: &Context<Self>) -> AnyElement {
        setting(
            texts::reset(),
            texts::reset_help(),
            div().flex().child(self.reset_button(cx)).into_any_element(),
        )
    }

    fn placement_button(&self, choice: Choice<AgentsPlacement>, cx: &Context<Self>) -> AnyElement {
        let Choice {
            value: placement,
            id,
            label,
        } = choice;
        let chosen = self.settings(cx).layout.workbench.agents_as == placement;
        ControlSpec::new(id, &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(if chosen {
                Emphasis::Selected
            } else {
                Emphasis::Normal
            })
            .text(label(), move |view, _, cx| {
                view.choose_agents_placement(placement, cx)
            })
    }

    fn dock_button(&self, choice: Choice<TerminalDock>, cx: &Context<Self>) -> AnyElement {
        let Choice {
            value: dock,
            id,
            label,
        } = choice;
        let chosen = self.settings(cx).layout.arrangement().terminal_dock() == dock;
        ControlSpec::new(id, &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(if chosen {
                Emphasis::Selected
            } else {
                Emphasis::Normal
            })
            .text(label(), move |view, _, cx| {
                view.choose_terminal_dock(dock, cx)
            })
    }

    fn reset_button(&self, cx: &Context<Self>) -> AnyElement {
        let mut reset = self.settings(cx).layout.clone();
        reset.reset_current();
        reset.terminal_open = false;
        ControlSpec::new("reset-layout", &self.controls, cx)
            .enabled(!self.closing(cx) && self.settings(cx).layout != reset)
            .tooltip(texts::reset())
            .icon_text(Icon::ResetLayout, texts::reset(), |view, _, cx| {
                view.reset_layout(cx)
            })
    }

    pub fn choose_terminal_dock(&mut self, dock: TerminalDock, cx: &mut Context<Self>) {
        if self.settings(cx).layout.arrangement().terminal_dock() != dock {
            self.edit_settings(cx, |settings| {
                settings.layout.arrangement_mut().set_terminal_dock(dock)
            });
            self.changed(cx);
        }
    }

    pub fn choose_agents_placement(&mut self, placement: AgentsPlacement, cx: &mut Context<Self>) {
        if self.settings(cx).layout.workbench.agents_as != placement {
            self.edit_settings(cx, |settings| {
                settings.layout.workbench.agents_as = placement
            });
            self.changed(cx);
        }
    }
}

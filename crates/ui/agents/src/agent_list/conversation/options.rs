// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:39.811744
//+ Revised: 	2026/11/24 07:48:37.284129
// -----------------------------------------------------------------------------

//! The selected session's model, effort and mode, as drop-down chips on the bottom row of the
//! message box, as VS Code's Claude Code draws its pickers.

use crate::{
    agent_list::{AgentList, AgentListEvent},
    agent_view::AgentView,
    assets::Icon,
    controls::{ControlSpec, Controls, Emphasis},
    shared::{Shared, SharedAccess},
    shell_data::Menu,
    theme,
};
use gpui::{AnyElement, App, Context, Entity, WeakEntity, Window, div, prelude::*};
use orin_agents::{AgentSnapshot, AgentStatus, ConfigOption, options::SHOWN_CATEGORIES};

/// Whether the session's options can change now, and what holds them when they can't.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Changes {
    Open,
    /// A turn is running, or the session is getting ready for one.
    Waiting,
    /// The session has ended.
    Over,
}

impl Changes {
    fn of(snapshot: &AgentSnapshot) -> Self {
        match snapshot.status {
            _ if snapshot.takes_options() => Self::Open,
            AgentStatus::Failed | AgentStatus::Stopped => Self::Over,
            _ => Self::Waiting,
        }
    }
}

/// One option's chip: the session it belongs to, the option, and whether it can change.
struct Chip<'a> {
    session: usize,
    option: &'a ConfigOption,
    changes: Changes,
}

/// The pickers of one session, found in the list by its view.
pub struct SessionOptions {
    shared: Entity<Shared>,
    controls: Controls,
    list: Entity<AgentList>,
    view: WeakEntity<AgentView>,
}

impl SharedAccess for SessionOptions {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl Render for SessionOptions {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self
            .list
            .read(cx)
            .agents
            .iter()
            .position(|agent| agent.view.downgrade() == self.view);
        let chips = session.and_then(|session| self.session_options(session, cx));
        div().flex_1().min_w_0().children(chips)
    }
}

impl SessionOptions {
    pub fn new(list: Entity<AgentList>, view: WeakEntity<AgentView>, cx: &App) -> Self {
        let (shared, controls) = {
            let list = list.read(cx);
            (list.shared.clone(), list.controls.clone())
        };
        Self {
            shared,
            controls,
            list,
            view,
        }
    }

    /// The agent's model, effort, and mode as drop-down chips, like a model picker.
    fn session_options(&self, selected: usize, cx: &Context<Self>) -> Option<AnyElement> {
        let snapshot = &self.list.read(cx).agents[selected].view.read(cx).snapshot;
        let shown = shown_options(snapshot);
        if shown.is_empty() {
            return None;
        }
        let changes = Changes::of(snapshot);
        let chips = shown.into_iter().map(|option| {
            let chip = Chip {
                session: selected,
                option,
                changes,
            };
            self.option_chip(&chip, cx)
        });
        let row = theme::row()
            .id("agent-options")
            .gap_1()
            .overflow_x_scroll()
            .children(chips);
        Some(row.into_any_element())
    }

    /// One option's current choice; pressing it opens the menu of its choices.
    fn option_chip(&self, chip: &Chip, cx: &Context<Self>) -> AnyElement {
        let option = chip.option;
        let id = format!("agent-option-chip-{}", option.id);
        let menu = option_menu(chip.session, option);
        let emphasis = chip_emphasis(&menu, self.list.read(cx).open_menu.as_ref());
        ControlSpec::new(id.clone(), &self.controls, cx)
            .enabled(chip.changes == Changes::Open && !self.closing(cx))
            .emphasis(emphasis)
            .tooltip(option_tooltip(option, chip.changes))
            .text_icon(
                option.current_name().to_owned(),
                Icon::ChevronDown,
                toggle_menu(menu, id),
            )
    }
}

/// The handler that opens or closes an option's menu, anchored to its chip.
fn toggle_menu(
    menu: Menu,
    anchor: String,
) -> impl Fn(&mut SessionOptions, &mut Window, &mut Context<SessionOptions>) + 'static {
    move |view, _, cx| {
        view.list
            .update(cx, |_, cx| cx.emit(toggle_event(&menu, &anchor)));
    }
}

/// The options a session shows as chips, in `SHOWN_CATEGORIES` order.
fn shown_options(snapshot: &AgentSnapshot) -> Vec<&ConfigOption> {
    SHOWN_CATEGORIES
        .iter()
        .filter_map(|category| {
            snapshot
                .config_options
                .iter()
                .find(|option| option.category.as_deref() == Some(*category))
        })
        .collect()
}

fn option_menu(session: usize, option: &ConfigOption) -> Menu {
    Menu::AgentOption {
        session,
        option: option.id.clone(),
    }
}

fn option_tooltip(option: &ConfigOption, changes: Changes) -> String {
    match changes {
        Changes::Open => format!("Choose the {}", option.name.to_lowercase()),
        Changes::Waiting => format!("{} can change once the agent is ready", option.name),
        Changes::Over => "This session has ended".to_owned(),
    }
}

/// The chip of `menu` is highlighted while its own menu is the one open.
fn chip_emphasis(menu: &Menu, open_menu: Option<&Menu>) -> Emphasis {
    if open_menu == Some(menu) {
        Emphasis::Selected
    } else {
        Emphasis::Normal
    }
}

fn toggle_event(menu: &Menu, anchor: &str) -> AgentListEvent {
    AgentListEvent::ToggleMenu {
        menu: menu.clone(),
        anchor: anchor.to_owned(),
    }
}

#[cfg(test)]
mod tests;

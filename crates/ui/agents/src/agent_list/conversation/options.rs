/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:39.811744
+ Revised: 	2026/12/27 04:03:58.740830
*/

//! The selected session's model, effort and mode, as drop-down chips on the bottom row of the
//! message box, as VS Code's Claude Code draws its pickers. While the conversation moves to another
//! engine, the model chip shows the model it moves to with a spinner. Given less room than they
//! need, the chips narrow and their labels end with "…", each chevron staying whole. A chat shows
//! no mode: it is held in the mode that asks before changing files.

use crate::{
    agent_list::{AgentList, AgentListEvent},
    agent_view::{AgentView, SwitchTarget},
    assets::Icon,
    controls::{ControlSpec, Controls, Emphasis},
    shared::{Shared, SharedAccess},
    shell_data::Menu,
    texts::{conversation, launch},
    theme,
};
use gpui::{AnyElement, App, Context, Entity, WeakEntity, Window, div, prelude::*};
use orin_agents::{AgentSnapshot, ConfigOption, options::SHOWN_CATEGORIES};

mod changes;
use changes::Changes;

/// One option's chip: the session it belongs to, the option, whether it can change, and the model
/// the conversation is moving to.
struct Chip<'a> {
    session: usize,
    option: &'a ConfigOption,
    changes: Changes,
    switching: Option<&'a SwitchTarget>,
}

/// The pickers of one session, found in the list by its view. They record into the controls of
/// the window the view is drawn in.
pub struct SessionOptions {
    shared: Entity<Shared>,
    controls: Controls,
    list: Entity<AgentList>,
    view: WeakEntity<AgentView>,
}

/// Give `view` its pickers, the session's model, effort and mode, unless it has them.
pub fn attach_chips(list: &Entity<AgentList>, view: &Entity<AgentView>, cx: &mut App) {
    if view.read(cx).chips.is_some() {
        return;
    }
    let (list, weak) = (list.clone(), view.downgrade());
    let options = cx.new(|cx| SessionOptions::new(list, weak, cx));
    view.update(cx, |view, _| view.chips = Some(options.into()));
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
        // As wide as its chips, ahead of the status beside them, which gives way first; past
        // that the model's chip shrinks to "…".
        div().flex().flex_shrink().min_w_0().children(chips)
    }
}

impl SessionOptions {
    fn new(list: Entity<AgentList>, view: WeakEntity<AgentView>, cx: &App) -> Self {
        let shared = list.read(cx).shared.clone();
        let controls = view.upgrade().map_or_else(
            || list.read(cx).controls.clone(),
            |view| view.read(cx).controls.clone(),
        );
        Self {
            shared,
            controls,
            list,
            view,
        }
    }

    /// The agent's model, effort, and mode as drop-down chips, like a model picker.
    fn session_options(&self, selected: usize, cx: &Context<Self>) -> Option<AnyElement> {
        let tab = &self.list.read(cx).agents[selected];
        let view = tab.view.read(cx);
        let mut shown = shown_options(&view.snapshot);
        if tab.place.is_chat() {
            shown.retain(|option| !option.is_mode());
        }
        if shown.is_empty() {
            return None;
        }
        let changes = Changes::of(&view.snapshot, view.switching_to());
        let chips = shown.into_iter().map(|option| {
            let chip = Chip {
                session: selected,
                option,
                changes,
                switching: view.switching_to().filter(|_| option.is_model()),
            };
            self.option_chip(&chip, cx)
        });
        let row = theme::row()
            .id("agent-options")
            .gap_1()
            .overflow_hidden()
            .children(chips);
        Some(row.into_any_element())
    }

    /// One option's current choice; pressing it opens the menu of its choices.
    fn option_chip(&self, chip: &Chip, cx: &Context<Self>) -> AnyElement {
        let option = chip.option;
        let id = format!("agent-option-chip-{}", option.id);
        let menu = option_menu(chip.session, option);
        let emphasis = chip_emphasis(&menu, self.list.read(cx).open_menu.as_ref());
        let (label, glyph) = match chip.switching {
            Some(target) => (target.model_name.clone(), Icon::Working),
            None => (option.current_name().to_owned(), Icon::ChevronDown),
        };
        // Only the model's name runs long; effort and mode keep their few letters whole.
        let spec = ControlSpec::new(id.clone(), &self.controls, cx);
        let spec = if option.is_model() {
            spec.shrinks()
        } else {
            spec
        };
        spec.enabled(chip.changes.opens(option) && !self.closing(cx))
            .emphasis(emphasis)
            .tooltip(chip_tooltip(chip))
            .text_icon(label, glyph, toggle_menu(menu, id))
    }
}

/// The handler that opens or closes an option's menu, anchored to its chip.
fn toggle_menu(
    menu: Menu,
    anchor: String,
) -> impl Fn(&mut SessionOptions, &mut Window, &mut Context<SessionOptions>) + 'static {
    move |view, window, cx| {
        let event = toggle_event(&menu, &anchor, window.window_handle().window_id());
        view.list.update(cx, |_, cx| cx.emit(event));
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

fn chip_tooltip(chip: &Chip) -> String {
    let option = chip.option;
    if let Some(target) = chip.switching {
        return conversation::switching_to(target.label());
    }
    match chip.changes {
        _ if chip.changes.opens(option) => launch::choose(option.shown_name().to_lowercase()),
        Changes::Over => launch::session_over().to_owned(),
        _ => launch::change_once_ready(option.shown_name()),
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

fn toggle_event(menu: &Menu, anchor: &str, window: gpui::WindowId) -> AgentListEvent {
    AgentListEvent::ToggleMenu {
        menu: menu.clone(),
        anchor: anchor.to_owned(),
        window,
    }
}

#[cfg(test)]
mod tests;

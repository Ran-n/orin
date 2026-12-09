/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:44.494178
+ Revised: 	2026/12/02 16:35:32.840166
*/

//! The choices for one option of an agent session, such as its model.

use super::entry::{Entry, Item};
use crate::agent_list::OptionChoice;
use crate::controls::Availability;
use crate::shared::SharedAccess;
use crate::workspace::Workspace;
use gpui::{Context, Window};
use orin_agents::{ConfigChoice, ConfigOption};

/// One choice of an agent's option: choosing it sets the option to that value.
/// One of the session's own choices for `option`, the current one ticked.
pub(super) fn choice_item(
    session: usize,
    option: &ConfigOption,
    choice: &ConfigChoice,
    availability: Availability,
) -> Item {
    let item = Item::new(
        format!("agent-option-{}-{}", option.id, choice.value),
        choice.name.clone(),
        set_option_action(session, option, choice),
    );
    item.checked(choice.value == option.current)
        .enabled(availability)
        .tooltip(choice.description.clone())
}

fn choice_entry(
    session: usize,
    option: &ConfigOption,
    choice: &ConfigChoice,
    availability: Availability,
) -> Entry {
    Entry::Item(choice_item(session, option, choice, availability))
}

/// The action that sets `option` to the choice's value for the agent in `session`.
fn set_option_action(
    session: usize,
    option: &ConfigOption,
    choice: &ConfigChoice,
) -> impl Fn(&mut Workspace, &mut Window, &mut Context<Workspace>) + 'static {
    let (id, value) = (option.id.clone(), choice.value.clone());
    move |view, _, cx| {
        view.agent_list.update(cx, |list, cx| {
            let choice = OptionChoice {
                option: &id,
                value: &value,
            };
            list.set_option(session, choice, cx)
        })
    }
}

/// The entries for every choice of `option`, in the order the agent lists them.
fn choice_entries(session: usize, option: &ConfigOption, availability: Availability) -> Vec<Entry> {
    option
        .choices
        .iter()
        .map(|choice| choice_entry(session, option, choice, availability))
        .collect()
}

impl Workspace {
    /// `None` when the session or the option no longer exists.
    pub(super) fn option_entries(
        &self,
        session: usize,
        option_id: &str,
        cx: &Context<Self>,
    ) -> Option<Vec<Entry>> {
        let tab = self.agent_list.read(cx).agents.get(session)?;
        let snapshot = &tab.view.read(cx).snapshot;
        let option = snapshot
            .config_options
            .iter()
            .find(|option| option.id == option_id)?;
        let availability = Availability::from(snapshot.takes_options() && !self.closing(cx));
        if option.is_model() {
            return Some(self.model_entries(session, availability, cx));
        }
        let mut entries = vec![Entry::Label(option.name.clone().into())];
        entries.extend(choice_entries(session, option, availability));
        Some(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::choice_entry;
    use crate::{
        controls::Availability,
        menus::entry::{Check, Entry},
    };
    use orin_agents::{ConfigChoice, ConfigOption};

    fn option() -> ConfigOption {
        ConfigOption {
            id: "model".into(),
            name: "Model".into(),
            category: Some("model".into()),
            current: "fast".into(),
            choices: vec![ConfigChoice {
                value: "fast".into(),
                name: "Fast".into(),
                description: None,
            }],
            legacy_model: false,
        }
    }

    fn item(entry: Entry) -> super::super::entry::Item {
        match entry {
            Entry::Item(item) => item,
            _ => panic!("a choice is an item"),
        }
    }

    #[test]
    fn regression_the_value_the_agent_uses_is_the_marked_choice() {
        let option = option();
        let entry = choice_entry(0, &option, &option.choices[0], Availability::Enabled);
        assert_eq!(item(entry).check(), Some(Check::Current));
    }

    #[test]
    fn unit_a_choice_the_agent_cannot_take_now_is_shown_but_not_chosen() {
        let option = option();
        let entry = choice_entry(0, &option, &option.choices[0], Availability::Disabled);
        assert!(
            !entry.choosable(),
            "a disabled choice can't be chosen from the keyboard"
        );
    }
}

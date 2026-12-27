/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.096965
+ Revised: 	2026/12/27 04:09:32.557708
*/

//! The fields of Settings › Agents › Launch: per agent, a name and a value for each variable and
//! the program it is started through. They are made from the settings when the page is made, and
//! again for one agent when a row is added or removed; each keystroke writes the agent's launch
//! back to the settings.
//!
//! Doesn't own: which names are usable (`orin-settings` `agent_launch.rs`), looking for the
//! wrapper (`launch_wrapper.rs`) or drawing the fields (`launch.rs`).

use crate::{
    controls::Controls,
    editor::TextEditor,
    settings_page::SettingsPage,
    shared::{Shared, SharedAccess},
    texts::launch as texts,
};
use gpui::{AppContext, Context, Entity, Subscription};
use orin_settings::{AgentLaunch, LaunchVariable, MAX_LAUNCH_VARIABLES, WorkspaceSettings};
use std::path::PathBuf;

/// The agents, by settings id, as the blocks name them.
pub const AGENTS: [(&str, &str); 3] = [
    ("claude", "Claude Code"),
    ("codex", "Codex"),
    ("gemini", "Gemini CLI"),
];

/// One variable's fields.
pub struct VariableRow {
    pub name: Entity<TextEditor>,
    pub value: Entity<TextEditor>,
}

/// One agent's fields, and what they listen to.
pub struct AgentFields {
    pub id: &'static str,
    pub rows: Vec<VariableRow>,
    pub wrapper: Entity<TextEditor>,
    /// The wrapper wasn't found when its field last lost the keyboard.
    pub wrapper_missing: bool,
    _listening: Vec<Subscription>,
    /// Listens for the wrapper field losing the keyboard (`launch_wrapper.rs`).
    pub(super) blur: Option<Subscription>,
}

/// Every agent's fields.
pub struct LaunchFields {
    pub agents: Vec<AgentFields>,
}

/// A one-line field holding `text`, writing agent `index`'s launch back on every change.
fn field(
    (id, text): (String, &str),
    index: usize,
    controls: &Controls,
    cx: &mut Context<SettingsPage>,
) -> (Entity<TextEditor>, Subscription) {
    let controls = controls.clone();
    let field = cx.new(|cx| {
        let mut field = TextEditor::prompt(&id, controls, cx);
        field.replace(0..0, text, cx);
        field
    });
    let listening = cx.observe(&field, move |page, _, cx| page.store_launch(index, cx));
    (field, listening)
}

/// The text a field holds.
pub(super) fn text_of(field: &Entity<TextEditor>, cx: &gpui::App) -> String {
    field.read(cx).buffer().text().to_owned()
}

/// The Name and Value fields of agent `index`'s variable `row`.
fn variable_fields(
    (index, row): (usize, usize),
    variable: &LaunchVariable,
    controls: &Controls,
    cx: &mut Context<SettingsPage>,
) -> (VariableRow, [Subscription; 2]) {
    let id = AGENTS[index].0;
    let name_id = format!("agents-launch-{id}-name-{row}");
    let (name, on_name) = field((name_id, &variable.name), index, controls, cx);
    let value_id = format!("agents-launch-{id}-value-{row}");
    let (value, on_value) = field((value_id, &variable.value), index, controls, cx);
    (VariableRow { name, value }, [on_name, on_value])
}

/// Agent `index`'s fields, made from `launch`.
fn agent_fields(
    index: usize,
    launch: &AgentLaunch,
    controls: &Controls,
    cx: &mut Context<SettingsPage>,
) -> AgentFields {
    let id = AGENTS[index].0;
    let mut listening = Vec::new();
    let mut rows = Vec::new();
    for (row, variable) in launch.env.iter().enumerate() {
        let (fields, on_change) = variable_fields((index, row), variable, controls, cx);
        listening.extend(on_change);
        rows.push(fields);
    }
    let wrapper_text = launch
        .wrapper
        .as_deref()
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default();
    let (wrapper, on_wrapper) = field(
        (format!("agents-launch-{id}-wrapper"), &wrapper_text),
        index,
        controls,
        cx,
    );
    listening.push(on_wrapper);
    AgentFields {
        id,
        rows,
        wrapper,
        wrapper_missing: false,
        _listening: listening,
        blur: None,
    }
}

impl LaunchFields {
    /// The fields for every agent, holding what the settings hold.
    pub fn new(
        shared: &Entity<Shared>,
        controls: &Controls,
        cx: &mut Context<SettingsPage>,
    ) -> Self {
        let settings = shared.read(cx).settings.clone();
        let agents = (0..AGENTS.len())
            .map(|index| agent_fields(index, &launch_of(&settings, index), controls, cx))
            .collect();
        Self { agents }
    }

    /// Have every empty field say what it takes in the language in use, before each drawing: it may
    /// have changed since the last one.
    pub(crate) fn name_fields(&self, cx: &mut Context<SettingsPage>) {
        let mut name = |field: &Entity<TextEditor>, text: &'static str| {
            field.update(cx, |field, _| field.placeholder = text)
        };
        for agent in &self.agents {
            for row in &agent.rows {
                name(&row.name, texts::name());
                name(&row.value, texts::value());
            }
            name(&agent.wrapper, texts::program_path());
        }
    }
}

/// Agent `index`'s launch as the settings hold it.
fn launch_of(settings: &WorkspaceSettings, index: usize) -> AgentLaunch {
    settings
        .agent_launch
        .get(AGENTS[index].0)
        .cloned()
        .unwrap_or_default()
}

impl SettingsPage {
    /// Write agent `index`'s fields back to the settings; an agent with nothing set leaves the
    /// file.
    pub(super) fn store_launch(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(fields) = self.launch.agents.get(index) else {
            return;
        };
        let env = fields
            .rows
            .iter()
            .map(|row| LaunchVariable {
                name: text_of(&row.name, cx).trim().to_owned(),
                value: text_of(&row.value, cx),
            })
            .collect();
        let wrapper = text_of(&fields.wrapper, cx).trim().to_owned();
        let launch = AgentLaunch {
            env,
            wrapper: (!wrapper.is_empty()).then(|| PathBuf::from(wrapper)),
        };
        let id = fields.id;
        self.change_settings(cx, |settings| {
            if launch.is_empty() {
                settings.agent_launch.remove(id);
            } else {
                settings.agent_launch.insert(id.to_owned(), launch);
            }
        });
        cx.notify();
    }

    /// Add an empty variable row to agent `index`, up to the most an agent can have.
    pub(crate) fn add_launch_variable(&mut self, index: usize, cx: &mut Context<Self>) {
        self.edit_launch(index, cx, |launch| {
            if launch.env.len() < MAX_LAUNCH_VARIABLES {
                launch.env.push(LaunchVariable::default());
            }
        });
    }

    /// Remove agent `index`'s variable `row`.
    pub(crate) fn remove_launch_variable(
        &mut self,
        (index, row): (usize, usize),
        cx: &mut Context<Self>,
    ) {
        self.edit_launch(index, cx, |launch| {
            if row < launch.env.len() {
                launch.env.remove(row);
            }
        });
    }

    /// Change agent `index`'s launch with `edit`, then make its fields again from it.
    fn edit_launch(
        &mut self,
        index: usize,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut AgentLaunch),
    ) {
        let mut launch = launch_of(self.settings(cx), index);
        edit(&mut launch);
        let id = AGENTS[index].0;
        let stored = launch.clone();
        self.edit_settings(cx, |settings| {
            if stored.is_empty() {
                settings.agent_launch.remove(id);
            } else {
                settings.agent_launch.insert(id.to_owned(), stored);
            }
        });
        let controls = self.controls.clone();
        let missing = self.launch.agents[index].wrapper_missing;
        let mut fields = agent_fields(index, &launch, &controls, cx);
        fields.wrapper_missing = missing;
        self.launch.agents[index] = fields;
        cx.notify();
    }
}

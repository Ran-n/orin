// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:44.360515
//+ Revised: 	2026/11/26 07:06:48.323406
// -----------------------------------------------------------------------------

//! The rows a menu is made of, and how each is drawn.

mod look;

use crate::{
    controls::{Availability, measured},
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, MouseButton, SharedString, Window, prelude::*, rgb};
use look::{item_row, label, separator};

/// What choosing a menu entry does.
pub(super) type MenuAction = Box<dyn Fn(&mut Workspace, &mut Window, &mut Context<Workspace>)>;

pub(super) enum Entry {
    Item(Item),
    Label(SharedString),
    Separator,
    Custom(AnyElement),
}

/// Whether the arrow keys are on an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Highlight {
    On,
    Off,
}

/// A condition such as "this is the highlighted entry" reads as whether the keys are on it.
impl From<bool> for Highlight {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

/// Whether a choice among several is the current one, which a tick marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Check {
    Current,
    Other,
}

/// A condition such as "this is the chosen value" reads as whether the choice is the current one.
impl From<bool> for Check {
    fn from(current: bool) -> Self {
        if current { Self::Current } else { Self::Other }
    }
}

/// A choice in a menu. It is enabled, with nothing beside its label, until told otherwise.
pub(super) struct Item {
    id: String,
    label: SharedString,
    /// Muted words on the right, such as a shortcut.
    detail: Option<SharedString>,
    /// `Some` for a choice among several, telling whether it is the current one.
    checked: Option<Check>,
    /// A status colour shown before the label.
    dot: Option<u32>,
    availability: Availability,
    tooltip: Option<SharedString>,
    action: MenuAction,
}

impl Entry {
    /// Whether the keyboard can choose it: a choice that is enabled.
    pub(super) fn choosable(&self) -> bool {
        matches!(self, Self::Item(item) if item.availability.is_enabled())
    }

    /// What choosing it does, when it can be chosen.
    pub(super) fn action(self) -> Option<MenuAction> {
        match self {
            Self::Item(item) if item.availability.is_enabled() => Some(item.action),
            _ => None,
        }
    }
}

impl Item {
    /// How the choice is marked among several: as the current one, as another, or not at all.
    #[cfg(test)]
    pub(super) fn check(&self) -> Option<Check> {
        self.checked
    }

    pub(super) fn new(
        id: impl Into<String>,
        label: impl Into<SharedString>,
        action: impl Fn(&mut Workspace, &mut Window, &mut Context<Workspace>) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            detail: None,
            checked: None,
            dot: None,
            availability: Availability::Enabled,
            tooltip: None,
            action: Box::new(action),
        }
    }

    pub(super) fn detail(mut self, detail: Option<impl Into<SharedString>>) -> Self {
        self.detail = detail.map(Into::into);
        self
    }

    pub(super) fn checked(mut self, check: impl Into<Check>) -> Self {
        self.checked = Some(check.into());
        self
    }

    pub(super) fn dot(mut self, color: u32) -> Self {
        self.dot = Some(color);
        self
    }

    pub(super) fn enabled(mut self, availability: impl Into<Availability>) -> Self {
        self.availability = availability.into();
        self
    }

    pub(super) fn tooltip(mut self, tooltip: Option<impl Into<SharedString>>) -> Self {
        self.tooltip = tooltip.map(Into::into);
        self
    }
}

impl Workspace {
    pub(super) fn menu_entry(
        &self,
        entry: Entry,
        highlight: Highlight,
        cx: &Context<Self>,
    ) -> AnyElement {
        match entry {
            Entry::Separator => separator(),
            Entry::Label(text) => label(&text),
            Entry::Custom(element) => element,
            Entry::Item(item) => self.menu_item(item, highlight, cx),
        }
    }

    fn menu_item(&self, item: Item, highlight: Highlight, cx: &Context<Self>) -> AnyElement {
        let availability = item.availability;
        let row = item_row(&item).child(measured(item.id.clone(), availability, &self.controls));
        if !availability.is_enabled() {
            return row.into_any_element();
        }
        let action = item.action;
        row.cursor_pointer()
            .when(highlight == Highlight::On, |row| {
                row.bg(rgb(theme::colors().hover))
            })
            .hover(|style| style.bg(rgb(theme::colors().hover)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |view, _, window, cx| {
                    cx.stop_propagation();
                    view.menu.after_choice = super::AfterChoice::SwallowRepeats;
                    view.close_menu(window, cx);
                    action(view, window, cx);
                }),
            )
            .into_any_element()
    }
}

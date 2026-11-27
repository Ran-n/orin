// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:11:29.129475
//+ Revised: 	2026/11/26 07:06:48.198375
// -----------------------------------------------------------------------------

//! The keyboard in an open menu: Up, Down, Tab, Home and End move through the choices, and Enter makes
//! the highlighted one. Escape is the keymap's.

use super::{OpenMenu, entry::Entry};
use crate::{regions::page_width, workspace::Workspace};
use gpui::{Context, KeyDownEvent, Window};

/// What a key does in an open menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuKey {
    Next,
    Previous,
    First,
    Last,
    Choose,
}

impl MenuKey {
    fn of(event: &KeyDownEvent) -> Option<Self> {
        let modifiers = event.keystroke.modifiers;
        if event.keystroke.key == "tab" && modifiers.shift {
            return Some(Self::Previous);
        }
        if modifiers.modified() {
            return None;
        }
        match event.keystroke.key.as_str() {
            // Tab stays in the open menu rather than moving the keyboard behind it.
            "tab" => Some(Self::Next),
            "down" => Some(Self::Next),
            "up" => Some(Self::Previous),
            "home" => Some(Self::First),
            "end" => Some(Self::Last),
            "enter" => Some(Self::Choose),
            _ => None,
        }
    }
}

/// The choice `key` moves to from `current`, around the ends of `choices`.
fn moved(choices: &[usize], current: Option<usize>, key: MenuKey) -> Option<usize> {
    let at = current.and_then(|current| choices.iter().position(|index| *index == current));
    let last = choices.len().checked_sub(1)?;
    let to = match (key, at) {
        (MenuKey::Next, Some(at)) if at < last => at + 1,
        (MenuKey::Previous, Some(at)) if at > 0 => at - 1,
        (MenuKey::Next | MenuKey::First, _) => 0,
        (MenuKey::Previous | MenuKey::Last, _) => last,
        (MenuKey::Choose, _) => return current,
    };
    choices.get(to).copied()
}

impl Workspace {
    pub(super) fn press_menu_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(key) = MenuKey::of(event) else {
            return;
        };
        let Some(entries) = self
            .menu
            .open
            .as_ref()
            .and_then(|open| self.menu_entries(&open.menu, page_width(window), cx))
        else {
            return;
        };
        cx.stop_propagation();
        if key == MenuKey::Choose {
            self.choose_highlighted(entries, window, cx);
        } else {
            self.move_highlight(&entries, key, cx);
        }
    }

    fn move_highlight(&mut self, entries: &[Entry], key: MenuKey, cx: &mut Context<Self>) {
        let choices: Vec<usize> = (0..entries.len())
            .filter(|index| entries[*index].choosable())
            .collect();
        let Some(open) = &mut self.menu.open else {
            return;
        };
        open.highlighted = moved(&choices, open.highlighted, key);
        if let Some(index) = open.highlighted {
            open.scroll.scroll_to_item(index);
        }
        cx.notify();
    }

    /// Make the highlighted choice, as a press on it does.
    fn choose_highlighted(
        &mut self,
        entries: Vec<Entry>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let highlighted = self.menu.open.as_ref().and_then(OpenMenu::highlighted);
        let action = highlighted
            .and_then(|index| entries.into_iter().nth(index))
            .and_then(Entry::action);
        if let Some(action) = action {
            self.close_menu(window, cx);
            action(self, window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{MenuKey, moved};

    #[test]
    fn unit_the_arrow_keys_walk_the_choices_and_wrap() {
        let choices = [1, 2, 5];
        assert_eq!(moved(&choices, None, MenuKey::Next), Some(1));
        assert_eq!(moved(&choices, Some(2), MenuKey::Next), Some(5));
        assert_eq!(moved(&choices, Some(5), MenuKey::Next), Some(1));
        assert_eq!(moved(&choices, None, MenuKey::Previous), Some(5));
        assert_eq!(moved(&choices, Some(1), MenuKey::Previous), Some(5));
        assert_eq!(moved(&choices, Some(5), MenuKey::First), Some(1));
        assert_eq!(moved(&choices, Some(1), MenuKey::Last), Some(5));
        assert_eq!(moved(&[], None, MenuKey::Next), None);
    }
}

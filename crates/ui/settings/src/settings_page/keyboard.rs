// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 01:04:22.265709
//+ Revised: 	2026/11/27 00:13:37.223020
// -----------------------------------------------------------------------------

//! Settings › Keyboard: every shortcut by what it does, grouped, with a search over names and
//! keys, and Reset all at the bottom, confirmed in place.

use super::setting;
use crate::shared::SharedAccess;
use crate::{
    controls::{ControlSpec, Emphasis},
    keymap::{self, Group, SHORTCUTS, Shortcut},
    settings_page::SettingsPage,
    theme,
};
use gpui::{AnyElement, Context, Div, div, prelude::*, px, rgb};

const NO_MATCH: &str = "No shortcut matches. Search for what it does or for its keys.";

/// What the shortcuts are listed against: the keys bound now, and the search, lowercased.
struct Search<'a> {
    current: &'a keymap::Resolved,
    query: &'a str,
}

impl SettingsPage {
    pub(super) fn keyboard_settings(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let search = self.keyboard.search.read(cx).buffer().text();
        let query = search.trim().to_lowercase();
        let current = keymap::current(cx);
        let search = Search {
            current: &current,
            query: &query,
        };
        let mut rows = vec![self.search_field().into_any_element()];
        let groups: Vec<AnyElement> = Group::ALL
            .iter()
            .filter_map(|group| self.group_setting(*group, &search, cx))
            .collect();
        if groups.is_empty() {
            rows.push(no_shortcut_matches());
        }
        rows.extend(groups);
        rows.push(self.reset_all_setting(cx));
        rows
    }

    /// The group's shortcuts that match the search, or nothing when none does.
    fn group_setting(
        &self,
        group: Group,
        search: &Search,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let Search { current, query } = *search;
        let shown: Vec<&'static Shortcut> = SHORTCUTS
            .iter()
            .filter(|entry| entry.group == group && matches(entry, &current[entry.key], query))
            .collect();
        let rows = shown
            .iter()
            .map(|entry| self.shortcut_row(entry, current, cx));
        let list = theme::column().gap_1().children(rows);
        (!shown.is_empty()).then(|| setting(group.title(), "", list.into_any_element()))
    }

    fn search_field(&self) -> Div {
        let colors = theme::colors();
        let height = theme::metric(theme::CODE_LINE) + 2. * theme::metric(theme::CODE_PADDING);
        div()
            .w_full()
            .h(px(height))
            .bg(rgb(colors.background))
            .border_1()
            .border_color(rgb(colors.border))
            .rounded_sm()
            .child(self.keyboard.search.clone())
    }

    fn reset_all_setting(&self, cx: &Context<Self>) -> AnyElement {
        let control = if self.keyboard.confirm_reset_all {
            self.reset_all_question(cx)
        } else {
            self.reset_all_button(cx)
        };
        setting(
            "Reset",
            "Every shortcut back to the keys Orin starts with.",
            control.into_any_element(),
        )
    }

    /// "Reset all?" with Yes and No, in place of the button.
    fn reset_all_question(&self, cx: &Context<Self>) -> Div {
        let yes = ControlSpec::new("keys-reset-all-yes", &self.controls, cx)
            .emphasis(Emphasis::Danger)
            .single_press()
            .enabled(!self.closing(cx))
            .text("Yes", |page, _, cx| page.reset_all_shortcuts(cx));
        let no =
            ControlSpec::new("keys-reset-all-no", &self.controls, cx).text("No", |page, _, cx| {
                page.keyboard.confirm_reset_all = false;
                cx.notify();
            });
        let question = div()
            .text_color(rgb(theme::colors().warning))
            .child("Reset all?");
        theme::row().gap_1().child(question).child(yes).child(no)
    }

    fn reset_all_button(&self, cx: &Context<Self>) -> Div {
        let changed = !self.settings(cx).keymap.overrides.is_empty();
        theme::row().child(
            ControlSpec::new("keys-reset-all", &self.controls, cx)
                .enabled(changed && !self.closing(cx))
                .text("Reset all shortcuts", |page, _, cx| {
                    page.keyboard.settle();
                    page.keyboard.confirm_reset_all = true;
                    cx.notify();
                }),
        )
    }
}

fn no_shortcut_matches() -> AnyElement {
    div()
        .text_color(rgb(theme::colors().muted))
        .child(NO_MATCH)
        .into_any_element()
}

/// Whether `entry` shows for `query`: its name or one of its keys contains it.
fn matches(entry: &Shortcut, keys: &[String], query: &str) -> bool {
    query.is_empty()
        || entry.name.to_lowercase().contains(query)
        || keys
            .iter()
            .any(|key| keymap::label(key).to_lowercase().contains(query))
}

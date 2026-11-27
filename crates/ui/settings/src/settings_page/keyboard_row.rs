// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 01:04:22.338213
//+ Revised: 	2026/11/27 00:13:37.152869
// -----------------------------------------------------------------------------

//! One shortcut in Settings › Keyboard: what it does, its keys (click to record new ones), what
//! a recorded key clashes with, and Reset when it differs from the default.

use crate::shared::SharedAccess;
use crate::{
    controls::{ControlSpec, Emphasis},
    keymap::{self, Resolved, Shortcut},
    settings_page::SettingsPage,
    theme,
};
use gpui::{AnyElement, Context, Div, div, prelude::*, rgb};

const RECORDING: &str = "Press the new keys… (Esc to cancel, Backspace for no key)";
const NO_KEY: &str = "No key";

/// What the shortcut does, in the text colour, taking the space the row leaves.
fn shortcut_name(entry: &'static Shortcut) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .text_color(rgb(theme::colors().text))
        .child(entry.name)
}

impl SettingsPage {
    pub(super) fn shortcut_row(
        &self,
        entry: &'static Shortcut,
        current: &Resolved,
        cx: &Context<Self>,
    ) -> AnyElement {
        let keys = &current[entry.key];
        theme::row()
            .gap_2()
            .child(shortcut_name(entry))
            .child(self.keys_button(entry, keys, cx))
            .children(self.clash_note(entry, current))
            .children(self.clash_is_here(entry).then(|| self.clash_buttons(cx)))
            .children((*keys != entry.defaults()).then(|| self.shortcut_reset_button(entry, cx)))
            .into_any_element()
    }

    fn shortcut_reset_button(&self, entry: &'static Shortcut, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new(format!("key-reset-{}", entry.key), &self.controls, cx)
            .enabled(!self.closing(cx))
            .text("Reset", move |page, _, cx| {
                page.reset_shortcut(entry.key, cx)
            })
    }

    /// The keys as caps; while recording, the prompt instead.
    fn keys_button(
        &self,
        entry: &'static Shortcut,
        keys: &[String],
        cx: &Context<Self>,
    ) -> AnyElement {
        let emphasis = if self.is_recording(entry) {
            Emphasis::Selected
        } else {
            Emphasis::Normal
        };
        ControlSpec::new(format!("key-{}", entry.key), &self.controls, cx)
            // Reset goes once pressed, and these keys move into its place.
            .single_press()
            .enabled(!self.closing(cx))
            .emphasis(emphasis)
            .tooltip("Click, then press the new keys")
            .text(self.keys_text(entry, keys), move |page, _, cx| {
                page.start_recording(entry.key, cx)
            })
    }

    /// Whether `entry`'s row is the one recording a key.
    fn is_recording(&self, entry: &Shortcut) -> bool {
        self.keyboard.recording == Some(entry.key)
    }

    /// What the keys button reads: the prompt while recording, else the keys or "No key".
    fn keys_text(&self, entry: &Shortcut, keys: &[String]) -> String {
        match (self.is_recording(entry), self.keyboard.refused) {
            (true, Some(why)) => format!("{}. {RECORDING}", why.reason()),
            (true, None) => RECORDING.to_owned(),
            _ if keys.is_empty() => NO_KEY.to_owned(),
            _ => keys
                .iter()
                .map(|key| keymap::label(key))
                .collect::<Vec<_>>()
                .join("  or  "),
        }
    }

    fn clash_is_here(&self, entry: &Shortcut) -> bool {
        self.keyboard
            .clash
            .as_ref()
            .is_some_and(|clash| clash.action == entry.key)
    }

    /// "<key> is also <action>" in the warning colour, on every row of a clash: one waiting for
    /// Use here, or keys two actions have now (a settings file edited by hand).
    fn clash_note(&self, entry: &Shortcut, current: &Resolved) -> Option<Div> {
        let (key, names) = self
            .pending_clash(entry)
            .or_else(|| bound_clash(entry, current))?;
        let text = format!("{} is also {}", keymap::label(&key), names.join(", "));
        Some(div().text_color(rgb(theme::colors().warning)).child(text))
    }

    /// The key of the clash waiting for an answer, and the actions on its other rows, when
    /// `entry` is on one of them.
    fn pending_clash(&self, entry: &Shortcut) -> Option<(String, Vec<&'static str>)> {
        let clash = self.keyboard.clash.as_ref()?;
        let others = if clash.action == entry.key {
            clash.others.clone()
        } else if clash.others.contains(&entry.key) {
            vec![clash.action]
        } else {
            return None;
        };
        let shortcuts = others.into_iter().filter_map(keymap::shortcut);
        Some((
            clash.key.clone(),
            shortcuts.map(|other| other.name).collect(),
        ))
    }

    fn clash_buttons(&self, cx: &Context<Self>) -> Div {
        theme::row()
            .gap_1()
            .child(
                ControlSpec::new("key-use-here", &self.controls, cx)
                    .emphasis(Emphasis::Primary)
                    .enabled(!self.closing(cx))
                    .text("Use here", |page, _, cx| page.use_here(cx)),
            )
            .child(ControlSpec::new("key-cancel", &self.controls, cx).text(
                "Cancel",
                |page, _, cx| {
                    page.keyboard.settle();
                    cx.notify();
                },
            ))
    }
}

/// The first of `entry`'s keys that other actions have too, and those actions.
fn bound_clash(entry: &Shortcut, current: &Resolved) -> Option<(String, Vec<&'static str>)> {
    current[entry.key].iter().find_map(|key| {
        let others = keymap::clashes(current, entry.key, key);
        let names: Vec<_> = others.iter().map(|other| other.name).collect();
        (!names.is_empty()).then(|| (key.clone(), names))
    })
}

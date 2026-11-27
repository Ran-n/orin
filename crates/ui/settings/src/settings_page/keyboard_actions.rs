// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 12:49:02.026986
//+ Revised: 	2026/11/27 00:13:37.079761
// -----------------------------------------------------------------------------

//! Changing shortcuts in Settings › Keyboard: recording a key, settling a clash, and putting the
//! defaults back. Each change is bound and saved at once.

use super::{
    SettingsPage,
    keyboard_state::{Clash, Pressed, pressed},
};
use crate::{keymap, shared::SharedAccess};
use gpui::{Context, Keystroke};
use std::collections::BTreeSet;

impl SettingsPage {
    /// Record the next key press for `action`.
    pub fn start_recording(&mut self, action: &'static str, cx: &mut Context<Self>) {
        self.keyboard.settle();
        self.keyboard.recording = Some(action);
        let page = cx.entity().downgrade();
        let interceptor = cx.intercept_keystrokes(move |event, _, cx| {
            cx.stop_propagation();
            let keystroke = event.keystroke.clone();
            if let Err(error) = page.update(cx, |page, cx| page.record(&keystroke, cx)) {
                tracing::warn!(target: "orin::keymap", %error, "Recording a shortcut ended early");
            }
        });
        self.keyboard.interceptor = Some(interceptor);
        cx.notify();
    }

    /// Take `keystroke` as the recording row's new key, unless it is refused or taken.
    pub fn record(&mut self, keystroke: &Keystroke, cx: &mut Context<Self>) {
        let Some(action) = self.keyboard.recording else {
            return;
        };
        match pressed(keystroke) {
            Pressed::Wait => return,
            Pressed::Cancel => self.keyboard.settle(),
            Pressed::Refused(why) => self.keyboard.refused = Some(why),
            Pressed::Clear => {
                self.keyboard.settle();
                self.set_keys(action, Vec::new(), cx);
            }
            Pressed::Key(key) => self.take_keys(action, vec![key], cx),
        }
        cx.notify();
    }

    /// Give `action` these keys, or hold them for Use here when another action has one.
    fn take_keys(&mut self, action: &'static str, keys: Vec<String>, cx: &mut Context<Self>) {
        self.keyboard.settle();
        let current = keymap::current(cx);
        let taken: Vec<_> = keys
            .iter()
            .flat_map(|key| {
                let others = keymap::clashes(&current, action, key);
                others.into_iter().map(move |entry| (entry, key))
            })
            .collect();
        let Some((_, key)) = taken.first() else {
            return self.set_keys(action, keys, cx);
        };
        let key = (*key).clone();
        // Once each: one action may hold two of the keys.
        let others: BTreeSet<_> = taken.iter().map(|(entry, _)| entry.key).collect();
        self.keyboard.clash = Some(Clash {
            action,
            key,
            others: others.into_iter().collect(),
            keys,
        });
        cx.notify();
    }

    /// Give the clashing keys to the action that asked for them; the others lose them.
    pub fn use_here(&mut self, cx: &mut Context<Self>) {
        let Some(clash) = self.keyboard.clash.take() else {
            return;
        };
        let current = keymap::current(cx);
        for other in clash.others {
            let keys = current[other]
                .iter()
                .filter(|key| !clash.keys.contains(key));
            self.set_keys(other, keys.cloned().collect(), cx);
        }
        self.set_keys(clash.action, clash.keys, cx);
    }

    /// Put `action`'s default keys back, asking first when another action has taken one of them.
    pub fn reset_shortcut(&mut self, action: &'static str, cx: &mut Context<Self>) {
        let defaults = keymap::shortcut(action).map(keymap::Shortcut::defaults);
        self.take_keys(action, defaults.unwrap_or_default(), cx);
    }

    /// Put every action's default keys back.
    pub fn reset_all_shortcuts(&mut self, cx: &mut Context<Self>) {
        self.keyboard.settle();
        if self.closing(cx) {
            return;
        }
        self.edit_settings(cx, |settings| settings.keymap.overrides.clear());
        self.rebind(cx);
    }

    /// Give `action` these keys, bind them at once, and save them; not while Orin closes, as its
    /// final save has its copy of the settings already.
    fn set_keys(&mut self, action: &'static str, keys: Vec<String>, cx: &mut Context<Self>) {
        if self.closing(cx) {
            return;
        }
        let defaults = keymap::shortcut(action).map_or_else(Vec::new, keymap::Shortcut::defaults);
        self.edit_settings(cx, |settings| settings.keymap.set(action, keys, &defaults));
        self.rebind(cx);
    }

    fn rebind(&mut self, cx: &mut Context<Self>) {
        let keymap = self.settings(cx).keymap.clone();
        keymap::apply(&keymap, cx);
        tracing::info!(target: "orin::keymap", changed = keymap.overrides.len(), "Shortcuts changed");
        self.changed(cx);
    }
}

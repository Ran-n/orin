/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/15 21:40:55.094944
+ Revised: 	2026/12/27 04:09:34.416436
*/

//! Which fonts the interface and the code use, and which ones can be chosen.

use crate::shared::SharedAccess;
use crate::{settings_page::SettingsPage, texts::appearance as texts, theme};
use gpui::{Context, Point, TextSystem};
use orin_settings::Appearance;

/// Which font a picker chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontSlot {
    Interface,
    Code,
}

impl FontSlot {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Interface => "interface",
            Self::Code => "code",
        }
    }

    pub(super) fn system_font(self) -> &'static str {
        match self {
            Self::Interface => theme::system_interface_font(),
            Self::Code => theme::system_code_font(),
        }
    }

    /// How the choice of no font in particular is listed.
    pub(super) fn system_default_label(self) -> String {
        texts::system_default(self.system_font())
    }

    /// What the button that opens its list says it does.
    pub(super) fn choose_label(self) -> &'static str {
        match self {
            Self::Interface => texts::choose_interface_font(),
            Self::Code => texts::choose_code_font(),
        }
    }

    /// The font chosen for this slot; `None` is the system font.
    pub(super) fn chosen(self, appearance: &Appearance) -> Option<&str> {
        match self {
            Self::Interface => appearance.interface_font.as_deref(),
            Self::Code => appearance.code_font.as_deref(),
        }
    }

    fn chosen_mut(self, appearance: &mut Appearance) -> &mut Option<String> {
        match self {
            Self::Interface => &mut appearance.interface_font,
            Self::Code => &mut appearance.code_font,
        }
    }
}

impl SettingsPage {
    pub fn toggle_font_picker(&mut self, slot: FontSlot, cx: &mut Context<Self>) {
        self.font_picker = (self.font_picker != Some(slot)).then_some(slot);
        self.font_scroll.set_offset(Point::default());
        if self.font_picker.is_some() && self.font_names.is_none() && !self.fonts_listing {
            self.list_fonts(cx);
        }
        cx.notify();
    }

    /// Read the installed fonts on the background executor, so the page keeps drawing; the picker
    /// shows a loading row until they arrive.
    fn list_fonts(&mut self, cx: &mut Context<Self>) {
        self.fonts_listing = true;
        let text = cx.text_system().clone();
        let listing = cx
            .background_executor()
            .spawn(async move { installed_names(&text) });
        cx.spawn(async move |page, cx| {
            let names = listing.await;
            let delivered = page.update(cx, |page, cx| {
                page.font_names = Some(names);
                page.fonts_listing = false;
                cx.notify();
            });
            if delivered.is_err() {
                tracing::debug!(target: "orin::settings", "the page closed before its fonts were listed");
            }
        })
        .detach();
    }

    /// Use `name` for `slot`, or the system font when `None`.
    /// Nothing is chosen while Orin closes: its final save has its copy of the settings already.
    pub fn choose_font(&mut self, slot: FontSlot, name: Option<String>, cx: &mut Context<Self>) {
        if self.closing(cx) {
            return;
        }
        let mut shared = self.shared.as_mut(cx);
        let target = slot.chosen_mut(&mut shared.settings.appearance);
        let changed = *target != name;
        *target = name;
        drop(shared);
        self.font_picker = None;
        if changed {
            self.changed(cx);
        } else {
            cx.notify();
        }
    }
}

/// GPUI 0.2.2 lists its own fallback families whether or not they are installed, and a missing
/// family can't be drawn, so only those known to ship with this operating system are offered.
/// The installed font families the picker lists, sorted and without duplicates.
fn installed_names(text: &TextSystem) -> Vec<String> {
    let mut names = text.all_font_names();
    names.retain(|name| installed_font(name));
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup();
    tracing::debug!(target: "orin::settings", count = names.len(), "system fonts listed");
    names
}

fn installed_font(name: &str) -> bool {
    !name.trim().is_empty()
        && !name.starts_with('.')
        && (!GPUI_FALLBACKS.contains(&name) || shipped_fallbacks().contains(&name))
}

/// The families GPUI lists whether or not they are installed.
const GPUI_FALLBACKS: [&str; 8] = [
    "Helvetica",
    "Segoe UI",
    "Ubuntu",
    "Adwaita Sans",
    "Cantarell",
    "Noto Sans",
    "DejaVu Sans",
    "Arial",
];

/// The fallback families that ship with the operating system this build runs on.
fn shipped_fallbacks() -> &'static [&'static str] {
    if cfg!(target_os = "windows") {
        &["Segoe UI", "Arial"]
    } else if cfg!(target_os = "macos") {
        &["Helvetica", "Arial"]
    } else {
        &[]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_font_list_leaves_out_hidden_and_unshipped_fallbacks() {
        assert!(!installed_font(".SystemUIFont"));
        assert!(!installed_font(".ZedMono"));
        assert!(!installed_font("Adwaita Sans"));
        assert!(!installed_font("  "));
        assert!(installed_font("Consolas"));
        assert_eq!(installed_font("Segoe UI"), cfg!(target_os = "windows"));
    }
}

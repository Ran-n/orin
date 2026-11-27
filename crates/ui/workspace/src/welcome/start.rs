// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:46.510197
//+ Revised: 	2026/11/26 10:09:45.393149
// -----------------------------------------------------------------------------

//! The Start section: one prominent button to open a folder, and quieter links below it.

use crate::shared::SharedAccess;
use crate::{
    assets::Icon,
    controls::{Availability, ControlSpec, Controls, Emphasis, icon, measured},
    keymap,
    layout::{RowPadding, press_row},
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, App, Context, Div, SharedString, Stateful, Window, div, prelude::*, rgb};
use orin_settings::SettingsSection;

const LINK_HEIGHT: f32 = 28.0;

/// What a Start link shows.
struct Link {
    id: &'static str,
    glyph: Icon,
    label: SharedString,
    shortcut: Option<String>,
    availability: Availability,
}

impl Workspace {
    pub(super) fn start_links(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let settings = Link {
            id: "welcome-settings",
            glyph: Icon::Settings,
            label: "Settings".into(),
            shortcut: keymap::shortcut_text("open_settings", cx),
            availability: Availability::from(!self.closing(cx)),
        };
        let open_settings = link(settings, &self.controls, cx, |view, window, cx| {
            view.open_settings(SettingsSection::Appearance, window, cx)
        });
        vec![self.open_folder_row(cx), open_settings]
    }

    /// Opening a folder is what this page is for, so it is the one prominent button; the
    /// other ways to start are quieter links.
    fn open_folder_row(&self, cx: &Context<Self>) -> AnyElement {
        let tooltip = self
            .project_switch_blocked(cx)
            .unwrap_or("Choose a project folder");
        // It opens a folder picker: a double click must not open two.
        let button = ControlSpec::new("welcome-open-folder", &self.controls, cx)
            .single_press()
            .enabled(self.can_open_project(cx))
            .emphasis(Emphasis::Primary)
            .large()
            .tooltip(tooltip)
            .icon_text(Icon::OpenFolder, "Open Folder…", |view, window, cx| {
                view.pick_project(window, cx)
            });
        theme::row()
            .gap_3()
            .pb_1()
            .child(button)
            .child(open_shortcut(cx))
            .into_any_element()
    }
}

/// A link-styled action with its icon and, optionally, its shortcut.
fn link(
    spec: Link,
    controls: &Controls,
    cx: &Context<Workspace>,
    action: impl Fn(&mut Workspace, &mut Window, &mut Context<Workspace>) + 'static,
) -> AnyElement {
    let (id, availability) = (spec.id, spec.availability);
    let row = link_row(spec).child(measured(id, availability, controls));
    if !availability.is_enabled() {
        return row.into_any_element();
    }
    pressable_link(row, cx, action)
}

/// The link as the pointer reaches it: highlighted on hover, and running `action` on a press.
fn pressable_link(
    row: Stateful<Div>,
    cx: &Context<Workspace>,
    action: impl Fn(&mut Workspace, &mut Window, &mut Context<Workspace>) + 'static,
) -> AnyElement {
    let row = row.hover(|style| style.bg(rgb(theme::colors().hover)));
    press_row(row, RowPadding::ONE, cx, action).into_any_element()
}

/// The link as drawn, before it is made to respond to the pointer.
fn link_row(spec: Link) -> Stateful<Div> {
    let colors = theme::colors();
    let tint = link_tint(spec.availability);
    let shortcut = spec.shortcut.map(|keys| link_shortcut(keys, colors.muted));
    theme::row()
        .id(spec.id)
        .relative()
        .h(theme::scaled(LINK_HEIGHT))
        .gap_2()
        .px_1()
        .rounded(theme::scaled(theme::RADIUS))
        .text_color(rgb(tint))
        .child(icon(spec.glyph, tint))
        .child(spec.label)
        .children(shortcut)
}

/// The link's colour: the accent while it can be used, the disabled text colour otherwise.
fn link_tint(availability: Availability) -> u32 {
    let colors = theme::colors();
    match availability {
        Availability::Enabled => colors.accent,
        Availability::Disabled => colors.disabled_text,
    }
}

fn link_shortcut(keys: String, color: u32) -> Div {
    div()
        .ml_2()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(color))
        .child(keys)
}

/// The shortcut that opens a folder, shown beside the Open Folder button.
fn open_shortcut(cx: &App) -> Div {
    div()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().muted))
        .children(keymap::shortcut_text("open_project", cx))
}

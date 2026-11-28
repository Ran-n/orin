// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 01:04:22.488264
//+ Revised: 	2026/11/28 19:06:39.248995
// -----------------------------------------------------------------------------

//! Settings › Keyboard as a component: what a key press means while recording, recording a key
//! saves and binds it, a bare letter is refused, a taken key waits for Use here, and Reset puts
//! the default back.

use super::{PageParts, Pressed, Refusal, SettingsPage, pressed};
use crate::{keymap, shared::Shared};
use gpui::{AppContext, Entity, Keystroke, TestAppContext};
use orin_settings::{Page, SettingsSection, WorkspaceSettings};

fn page(cx: &mut TestAppContext) -> (Entity<SettingsPage>, Entity<Shared>) {
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let window_focus = cx.update(|cx| cx.focus_handle());
    let parts = PageParts {
        accounts: cx.new(|_| gpui::Empty).into(),
        updates: cx.new(|_| gpui::Empty).into(),
        window_focus,
        log_path: None,
    };
    let controls = crate::controls::Controls::default();
    let page = cx.new(|cx| SettingsPage::new(shared.clone(), controls, parts, cx));
    cx.update(|cx| keymap::apply(&Default::default(), cx));
    (page, shared)
}

fn key(text: &str) -> Keystroke {
    Keystroke::parse(text).unwrap()
}

/// The keys `action` has by default on this platform: Ctrl on Windows and Linux, Cmd on macOS.
fn defaults(action: &str) -> Vec<String> {
    keymap::shortcut(action).expect("an action").defaults()
}

fn record(page: &Entity<SettingsPage>, action: &'static str, keys: &str, cx: &mut TestAppContext) {
    page.update(cx, |page, cx| {
        page.start_recording(action, cx);
        page.record(&key(keys), cx);
    });
}

#[test]
fn a_key_needs_ctrl_alt_or_cmd_unless_it_is_a_function_key() {
    assert_eq!(
        pressed(&key("ctrl-alt-a")),
        Pressed::Key("ctrl-alt-a".into())
    );
    assert_eq!(pressed(&key("f5")), Pressed::Key("f5".into()));
    let types = || Pressed::Refused(Refusal::Types);
    assert_eq!(pressed(&key("a")), types());
    assert_eq!(pressed(&key("shift-a")), types());
    assert_eq!(pressed(&key("7")), types());
    assert_eq!(pressed(&key("escape")), Pressed::Cancel);
    assert_eq!(pressed(&key("backspace")), Pressed::Clear);
    let reserved = Pressed::Refused(Refusal::Edits);
    assert_eq!(
        pressed(&key("ctrl-backspace")),
        reserved,
        "it deletes a word"
    );
    assert_eq!(pressed(&key("ctrl-shift")), Pressed::Wait);
}

#[gpui::test]
fn component_recording_a_key_saves_and_binds_it(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    record(&page, "show_all_agents", "ctrl-alt-a", cx);
    shared.read_with(cx, |shared, _| {
        assert_eq!(
            shared.settings.keymap.overrides["show_all_agents"],
            ["ctrl-alt-a"]
        );
        assert!(shared.dirty.is_some());
    });
    cx.update(|cx| assert_eq!(keymap::keys("show_all_agents", cx), ["ctrl-alt-a"]));
    page.read_with(cx, |page, _| assert!(page.keyboard.recording.is_none()));
}

#[gpui::test]
fn component_a_bare_letter_is_refused_and_recording_goes_on(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    record(&page, "show_all_agents", "a", cx);
    page.read_with(cx, |page, _| {
        assert_eq!(page.keyboard.recording, Some("show_all_agents"));
        assert_eq!(page.keyboard.refused, Some(Refusal::Types));
    });
    page.update(cx, |page, cx| page.record(&key("escape"), cx));
    page.read_with(cx, |page, _| assert!(page.keyboard.recording.is_none()));
    shared.read_with(cx, |shared, _| {
        assert!(shared.settings.keymap.overrides.is_empty())
    });
}

#[gpui::test]
fn component_use_here_moves_a_taken_key(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    let taken = &defaults("new_agent")[0];
    record(&page, "show_all_agents", taken, cx);
    page.read_with(cx, |page, _| {
        let clash = page
            .keyboard
            .clash
            .as_ref()
            .expect("Start an agent's key is taken");
        assert_eq!(clash.others, ["new_agent"]);
    });
    shared.read_with(cx, |shared, _| {
        assert!(shared.settings.keymap.overrides.is_empty())
    });
    page.update(cx, |page, cx| page.use_here(cx));
    cx.update(|cx| {
        assert_eq!(
            keymap::keys("show_all_agents", cx),
            std::slice::from_ref(taken)
        );
        assert!(
            keymap::keys("new_agent", cx).is_empty(),
            "Start an agent has no key now"
        );
    });
}

#[gpui::test]
fn component_reset_puts_the_defaults_back(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    record(&page, "larger_text", "ctrl-alt-l", cx);
    record(&page, "show_files", "ctrl-alt-f", cx);
    page.update(cx, |page, cx| page.reset_shortcut("larger_text", cx));
    cx.update(|cx| assert_eq!(keymap::keys("larger_text", cx).len(), 2, "both defaults"));
    page.update(cx, |page, cx| page.reset_all_shortcuts(cx));
    shared.read_with(cx, |shared, _| {
        assert!(shared.settings.keymap.overrides.is_empty())
    });
    cx.update(|cx| assert_eq!(keymap::keys("show_files", cx), defaults("show_files")));
}

#[gpui::test]
fn component_recording_takes_the_key_before_the_shortcuts(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    let window = cx.add_window_view(|_, _| gpui::Empty).1;
    page.update(window, |page, cx| page.start_recording("show_files", cx));
    window.simulate_keystrokes("ctrl-alt-f");
    shared.read_with(window, |shared, _| {
        assert_eq!(
            shared.settings.keymap.overrides["show_files"],
            ["ctrl-alt-f"]
        );
    });
}

#[gpui::test]
fn component_the_search_is_remembered_and_restored(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    page.update(cx, |page, cx| {
        page.keyboard
            .search
            .update(cx, |field, cx| field.replace(0..0, "agent", cx));
    });
    cx.run_until_parked();
    let saved = shared.read_with(cx, |shared, _| shared.settings.clone());
    assert_eq!(saved.keyboard_search, "agent");
    let restored = cx.new(|_| Shared::new(saved, None));
    let parts = PageParts {
        accounts: cx.new(|_| gpui::Empty).into(),
        updates: cx.new(|_| gpui::Empty).into(),
        window_focus: cx.update(|cx| cx.focus_handle()),
        log_path: None,
    };
    let controls = crate::controls::Controls::default();
    let page = cx.new(|cx| SettingsPage::new(restored, controls, parts, cx));
    page.read_with(cx, |page, cx| {
        assert_eq!(page.keyboard.search.read(cx).buffer().text(), "agent");
    });
}

#[gpui::test]
fn component_backspace_leaves_the_action_without_a_key(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    record(&page, "toggle_terminal", "backspace", cx);
    shared.read_with(cx, |shared, _| {
        assert!(shared.settings.keymap.overrides["toggle_terminal"].is_empty());
    });
    cx.update(|cx| {
        assert!(keymap::keys("toggle_terminal", cx).is_empty());
        assert_eq!(keymap::shortcut_text("toggle_terminal", cx), None);
    });
}

#[gpui::test]
fn regression_a_key_that_edits_text_is_refused(cx: &mut TestAppContext) {
    // Ctrl+C could be taken, and copying then stopped working everywhere.
    let (page, shared) = page(cx);
    record(&page, "show_all_agents", "ctrl-c", cx);
    page.read_with(cx, |page, _| {
        assert_eq!(page.keyboard.recording, Some("show_all_agents"));
        assert_eq!(page.keyboard.refused, Some(Refusal::Edits));
    });
    shared.read_with(cx, |shared, _| {
        assert!(shared.settings.keymap.overrides.is_empty())
    });
}

#[gpui::test]
fn regression_reset_asks_before_taking_a_key_back(cx: &mut TestAppContext) {
    // Reset gave the default back while another action kept it: two actions, one key.
    let (page, _shared) = page(cx);
    let default = defaults("new_agent");
    record(&page, "new_agent", "ctrl-shift-n", cx);
    record(&page, "show_all_agents", &default[0], cx);
    page.update(cx, |page, cx| page.reset_shortcut("new_agent", cx));
    cx.update(|cx| assert_eq!(keymap::keys("new_agent", cx), ["ctrl-shift-n"]));
    page.read_with(cx, |page, _| {
        let clash = page.keyboard.clash.as_ref().expect("it asks first");
        assert_eq!(
            (clash.action, &clash.others[..]),
            ("new_agent", &["show_all_agents"][..])
        );
    });
    page.update(cx, |page, cx| page.use_here(cx));
    cx.update(|cx| {
        assert_eq!(keymap::keys("new_agent", cx), default);
        assert!(keymap::keys("show_all_agents", cx).is_empty());
    });
}

#[gpui::test]
fn component_use_here_gives_every_default_back(cx: &mut TestAppContext) {
    let (page, _shared) = page(cx);
    record(&page, "larger_text", "ctrl-alt-l", cx);
    record(&page, "show_files", &defaults("larger_text")[0], cx);
    page.update(cx, |page, cx| {
        page.reset_shortcut("larger_text", cx);
        page.use_here(cx);
    });
    cx.update(|cx| {
        assert_eq!(keymap::keys("larger_text", cx).len(), 2);
        assert!(keymap::keys("show_files", cx).is_empty());
    });
}

#[gpui::test]
fn regression_leaving_the_section_gives_the_keys_back(cx: &mut TestAppContext) {
    // A shortcut that closed the page left the row recording: every key press was taken.
    for page_after in [None, Some(Page::Settings(SettingsSection::Layout))] {
        let (page, shared) = page(cx);
        let show = |to: Option<Page>, cx: &mut TestAppContext| {
            shared.update(cx, |shared, cx| {
                shared.edit(cx, |settings| settings.page = to)
            });
        };
        show(Some(Page::Settings(SettingsSection::Keyboard)), cx);
        page.update(cx, |page, cx| {
            page.start_recording("show_files", cx);
            page.font_picker = Some(super::FontSlot::Code);
        });
        shared.update(cx, |_, cx| cx.notify());
        page.read_with(cx, |page, _| assert!(page.keyboard.recording.is_some()));
        show(page_after, cx);
        page.read_with(cx, |page, _| {
            assert!(page.keyboard.recording.is_none() && page.keyboard.interceptor.is_none());
            assert!(page.font_picker.is_none());
        });
    }
}

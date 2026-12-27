/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 01:04:22.195678
+ Revised: 	2026/12/27 03:40:25.057279
*/

//! The keys in force from defaults and the user's changes, clashes, and how keys are shown.

use super::*;
use orin_settings::Keymap;

/// The first key `action` has by default on this platform: Ctrl on Windows and Linux, Cmd on macOS.
fn first_default(action: &str) -> String {
    shortcut(action).expect("an action").defaults().remove(0)
}

fn changed(action: &str, keys: &[&str]) -> Keymap {
    let mut keymap = Keymap::default();
    let keys = keys.iter().map(|&key| key.to_owned()).collect();
    keymap.overrides.insert(action.to_owned(), keys);
    keymap
}

#[test]
fn every_action_has_a_unique_name_and_defaults_that_bind() {
    let mut names: Vec<_> = SHORTCUTS.iter().map(|entry| entry.key).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), SHORTCUTS.len());
    for entry in SHORTCUTS {
        for key in entry.defaults() {
            assert_eq!(
                normalized(&key).as_deref(),
                Some(key.as_str()),
                "{}",
                entry.key
            );
            (entry.bind)(&key);
        }
    }
}

#[test]
fn no_two_actions_share_a_default_key() {
    let resolved = resolve(&Keymap::default());
    for entry in SHORTCUTS {
        for key in &resolved[entry.key] {
            assert!(clashes(&resolved, entry.key, key).is_empty(), "{key}");
        }
    }
}

/// The keys each action has on one platform.
fn platform_keys(
    keys: impl Fn(&Shortcut) -> &'static [&'static str],
) -> Vec<(&'static str, &'static str)> {
    let of = |entry: &'static Shortcut| keys(entry).iter().map(|&key| (key, entry.key));
    SHORTCUTS.iter().flat_map(of).collect()
}

#[test]
fn no_platforms_defaults_share_a_key_or_take_an_editing_one() {
    for mut keys in [
        platform_keys(|entry| entry.others),
        platform_keys(|entry| entry.mac),
    ] {
        keys.sort_unstable();
        for pair in keys.windows(2) {
            assert_ne!(pair[0].0, pair[1].0, "{} and {}", pair[0].1, pair[1].1);
        }
        for (key, action) in keys {
            assert!(!is_editing_key(key), "{action} is {key}");
        }
    }
}

#[test]
fn tabs_have_the_keys_vs_code_gives_them() {
    for (action, others, mac) in [
        ("next_tab", "ctrl-pagedown", "alt-cmd-right"),
        ("previous_tab", "ctrl-pageup", "alt-cmd-left"),
        ("close_tab", "ctrl-w", "cmd-w"),
    ] {
        let entry = shortcut(action).expect("the action");
        assert_eq!((entry.others, entry.mac), (&[others][..], &[mac][..]));
    }
}

#[test]
fn mentioning_the_file_is_alt_k_an_agents_key_that_takes_no_editing_key() {
    let entry = shortcut("mention_in_agent").expect("the action");
    assert_eq!((entry.others, entry.mac), (&["alt-k"][..], &["alt-k"][..]));
    assert_eq!(entry.group, Group::Agents);
    assert_eq!(entry.name(), "Mention the file in the agent's message");
    assert!(!is_editing_key("alt-k"));
    let resolved = resolve(&Keymap::default());
    assert!(clashes(&resolved, "mention_in_agent", "alt-k").is_empty());
}

#[test]
fn reopening_a_closed_session_is_ctrl_shift_t_an_agents_key_that_takes_no_editing_key() {
    let entry = shortcut("reopen_closed_session").expect("the action");
    assert_eq!(
        (entry.others, entry.mac),
        (&["ctrl-shift-t"][..], &["cmd-shift-t"][..])
    );
    assert_eq!(entry.group, Group::Agents);
    assert_eq!(entry.name(), "Reopen the closed session");
    assert!(!is_editing_key("ctrl-shift-t") && !is_editing_key("cmd-shift-t"));
    let resolved = resolve(&Keymap::default());
    let key = first_default("reopen_closed_session");
    assert!(clashes(&resolved, "reopen_closed_session", &key).is_empty());
}

#[test]
fn going_to_the_message_box_is_ctrl_shift_i_and_the_last_message_has_no_key() {
    let entry = shortcut("focus_composer").expect("the action");
    assert_eq!(
        (entry.others, entry.mac),
        (&["ctrl-shift-i"][..], &["cmd-escape"][..])
    );
    assert_eq!(entry.group, Group::Agents);
    assert!(!is_editing_key("ctrl-shift-i") && !is_editing_key("cmd-escape"));
    let resolved = resolve(&Keymap::default());
    let key = first_default("focus_composer");
    assert!(clashes(&resolved, "focus_composer", &key).is_empty());
    let last = shortcut("focus_last_message").expect("the action");
    assert!(
        last.others.is_empty() && last.mac.is_empty(),
        "no key, as in VS Code"
    );
    assert_eq!(last.group, Group::Agents);
}

#[test]
fn the_focus_view_is_ctrl_alt_f_an_agents_key_that_takes_no_editing_key() {
    let entry = shortcut("toggle_focus_view").expect("the action");
    assert_eq!(
        (entry.others, entry.mac),
        (&["ctrl-alt-f"][..], &["ctrl-alt-f"][..])
    );
    assert_eq!(entry.group, Group::Agents);
    assert!(!is_editing_key("ctrl-alt-f"));
    let resolved = resolve(&Keymap::default());
    let key = first_default("toggle_focus_view");
    assert!(clashes(&resolved, "toggle_focus_view", &key).is_empty());
}

#[test]
fn the_users_keys_replace_the_defaults_and_none_means_no_key() {
    let resolved = resolve(&changed("show_all_agents", &["ctrl-alt-a"]));
    assert_eq!(resolved["show_all_agents"], ["ctrl-alt-a"]);
    assert_eq!(resolved["larger_text"].len(), 2);
    let resolved = resolve(&changed("show_all_agents", &[]));
    assert!(resolved["show_all_agents"].is_empty());
}

#[test]
fn an_unknown_action_or_key_is_dropped_and_the_rest_apply() {
    let mut keymap = changed("no_such_action", &["ctrl-k"]);
    keymap.overrides.insert(
        "new_agent".into(),
        vec!["ctrl-k ctrl-s".into(), "ctrl-m".into()],
    );
    let resolved = resolve(&keymap);
    assert!(!resolved.contains_key("no_such_action"));
    assert_eq!(resolved["new_agent"], ["ctrl-m"]);
}

#[test]
fn a_clash_is_found_from_either_side() {
    let taken = first_default("new_agent");
    let resolved = resolve(&changed("show_all_agents", &[&taken]));
    let names = |action, key| -> Vec<_> {
        clashes(&resolved, action, key)
            .iter()
            .map(|entry| entry.key)
            .collect()
    };
    assert_eq!(names("show_all_agents", &taken), ["new_agent"]);
    assert_eq!(names("new_agent", &taken), ["show_all_agents"]);
}

#[test]
fn keys_are_shown_as_each_platform_writes_them() {
    assert_eq!(label_for("ctrl-shift-a", KeyStyle::Words), "Ctrl+Shift+A");
    assert_eq!(label_for("cmd-shift-a", KeyStyle::Mac), "⇧⌘A");
    assert_eq!(label_for("ctrl-`", KeyStyle::Words), "Ctrl+`");
    assert_eq!(
        label_for("ctrl-shift-enter", KeyStyle::Words),
        "Ctrl+Shift+Enter"
    );
    assert_eq!(label_for("alt-f5", KeyStyle::Words), "Alt+F5");
    assert_eq!(label_for("ctrl-alt-b", KeyStyle::Mac), "⌃⌥B");
}

#[gpui::test]
fn applying_binds_the_keys_and_tooltips_follow(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        // Each platform's own key and way of writing it: "Ctrl+N", or "⌘N" on macOS.
        let shown = |key: &str| format!("Start an agent ({})", label(key));
        let default = first_default("new_agent");
        assert_eq!(
            with_keys("Start an agent", "new_agent", cx),
            shown(&default)
        );
        apply(&changed("new_agent", &["alt-n"]), cx);
        assert_eq!(keys("new_agent", cx), ["alt-n"]);
        assert_eq!(with_keys("Start an agent", "new_agent", cx), shown("alt-n"));
        let bindings = cx.key_bindings();
        let bound = bindings
            .borrow()
            .bindings()
            .any(|binding| binding.action().name() == "orin::NewAgent");
        assert!(bound);
        apply(&changed("new_agent", &[]), cx);
        assert_eq!(
            with_keys("Start an agent", "new_agent", cx),
            "Start an agent"
        );
    });
}

#[test]
fn regression_an_editing_key_written_into_the_settings_file_is_not_bound() {
    // Settings › Keyboard refused it, but one typed into the file took Ctrl+C from every editor.
    let resolved = resolve(&changed("new_agent", &["ctrl-c", "ctrl-m"]));
    assert_eq!(resolved["new_agent"], ["ctrl-m"]);
}

#[test]
fn unit_only_what_an_action_does_follows_the_language() {
    use orin_i18n::{Language, within};
    let entry = shortcut("new_agent").expect("the action");
    assert_eq!(entry.name(), "Start an agent");
    within(Language::Galician, || {
        assert_eq!(entry.name(), "Iniciar un axente");
        assert_eq!(Group::Window.title(), "Xanela");
        assert!(
            shortcut("new_agent").is_some(),
            "stored under the same name"
        );
    });
}

#[test]
fn unit_each_action_is_named_by_its_own_text() {
    let mut names: Vec<_> = SHORTCUTS.iter().map(Shortcut::name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), SHORTCUTS.len());
}

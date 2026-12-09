/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 05:43:04.861789
+ Revised: 	2026/12/02 16:35:30.076069
*/

//! Settings › Agents as a component: its checkboxes, each of which a click turns off and the
//! settings keep.

use super::tests::page;
use crate::shared::Shared;
use gpui::{Entity, ParentElement, Styled, TestAppContext, VisualTestContext};
use orin_settings::{AgentChat, ContextFrom, HistoryAge, SettingsSection};

/// Reads the choice one checkbox shows.
type Choice = fn(&AgentChat) -> bool;

/// Each checkbox's control and the choice it shows.
const CHECKBOXES: [(&str, Choice); 9] = [
    ("agents-leave-out-ignored", |chat| {
        chat.mentions_leave_out_ignored
    }),
    ("agents-send-open-file", |chat| chat.send_open_file),
    ("agents-send-selection", |chat| chat.send_selection),
    ("agents-continue-after-restart", |chat| {
        chat.after_restart == orin_settings::AfterRestart::Continue
    }),
    ("agents-escape-stops", |chat| {
        chat.escape == orin_settings::EscapeKey::Stops
    }),
    ("agents-scroll-on-send", |chat| {
        chat.on_send == orin_settings::SendScroll::ToEnd
    }),
    ("agents-pin-prompt", |chat| {
        chat.pin_prompt == orin_settings::PinPrompt::Pin
    }),
    ("agents-save-before-send", |chat| {
        chat.before_send == orin_settings::BeforeSend::SaveFiles
    }),
    ("agents-message-times", |chat| {
        chat.message_times == orin_settings::MessageTimes::Shown
    }),
];

#[gpui::test]
fn component_the_agents_section_lists_its_checkboxes_and_a_click_turns_each_off(
    cx: &mut TestAppContext,
) {
    let (page, shared) = page(cx);
    shared.update(cx, |shared, _| shared.folder_open = true);
    let (_, cx) = cx.add_window_view(|_, _| gpui::Empty);
    cx.update(|window, cx| {
        page.update(cx, |page, cx| {
            page.open(SettingsSection::Agents, window, cx)
        });
    });
    for checkbox in CHECKBOXES {
        click_off(&page, &shared, checkbox, cx);
    }
    shared.read_with(cx, |shared, _| {
        assert!(shared.dirty.is_some(), "the changes are saved")
    });
}

fn click_off(
    page: &Entity<super::SettingsPage>,
    shared: &Entity<Shared>,
    (id, choice): (&str, Choice),
    cx: &mut VisualTestContext,
) {
    cx.draw(
        gpui::Point::default(),
        gpui::size(gpui::px(900.), gpui::px(1600.)),
        |_, _| gpui::div().size_full().child(page.clone()),
    );
    let checkbox = page.read_with(cx, |page, _| page.controls.borrow()[id].clone());
    assert!(checkbox.enabled, "{id}");
    let on = |cx: &mut VisualTestContext| {
        shared.read_with(cx, |shared, _| choice(&shared.settings.agent_chat))
    };
    assert!(on(cx), "{id} is on by default");
    let middle = gpui::point(
        gpui::px(checkbox.x + checkbox.width / 2.),
        gpui::px(checkbox.y + checkbox.height / 2.),
    );
    cx.simulate_click(middle, gpui::Modifiers::default());
    assert!(!on(cx), "{id} is off after a click");
}

#[gpui::test]
fn component_the_context_meter_choice_starts_at_half_and_a_click_picks_another(
    cx: &mut TestAppContext,
) {
    let (page, shared) = page(cx);
    shared.update(cx, |shared, _| shared.folder_open = true);
    let (_, cx) = cx.add_window_view(|_, _| gpui::Empty);
    cx.update(|window, cx| {
        page.update(cx, |page, cx| {
            page.open(SettingsSection::Agents, window, cx)
        });
    });
    let chosen = |cx: &mut VisualTestContext| {
        shared.read_with(cx, |shared, _| shared.settings.agent_chat.context_from)
    };
    assert_eq!(chosen(cx), ContextFrom::Half);
    for (id, value) in [
        ("agents-context-from-0", ContextFrom::Zero),
        ("agents-context-from-75", ContextFrom::ThreeQuarters),
        ("agents-context-from-25", ContextFrom::Quarter),
        ("agents-context-from-50", ContextFrom::Half),
    ] {
        click(&page, id, cx);
        assert_eq!(chosen(cx), value, "{id}");
    }
    shared.read_with(cx, |shared, _| {
        assert!(shared.dirty.is_some(), "the choice is saved")
    });
}

/// Draw the whole page in a window tall enough to hold it, then click the control `id`.
fn click(page: &Entity<super::SettingsPage>, id: &str, cx: &mut VisualTestContext) {
    let size = gpui::size(gpui::px(900.), gpui::px(3000.));
    cx.simulate_resize(size);
    page.update(cx, |page, cx| {
        // Drawn afresh, so every control on screen is registered again.
        page.controls.borrow_mut().clear();
        cx.notify();
    });
    cx.draw(gpui::Point::default(), size, |_, _| {
        gpui::div().size_full().child(page.clone())
    });
    let button = page.read_with(cx, |page, _| page.controls.borrow().get(id).cloned());
    let button = button.unwrap_or_else(|| panic!("{id} is never on screen"));
    assert!(button.enabled, "{id}");
    let middle = gpui::point(
        gpui::px(button.x + button.width / 2.),
        gpui::px(button.y + button.height / 2.),
    );
    cx.simulate_click(middle, gpui::Modifiers::default());
}

#[gpui::test]
fn component_the_history_age_starts_at_fourteen_days_and_a_click_picks_another(
    cx: &mut TestAppContext,
) {
    let (page, shared) = page(cx);
    shared.update(cx, |shared, _| shared.folder_open = true);
    let (_, cx) = cx.add_window_view(|_, _| gpui::Empty);
    cx.update(|window, cx| {
        page.update(cx, |page, cx| {
            page.open(SettingsSection::Agents, window, cx)
        });
    });
    let chosen = |cx: &mut VisualTestContext| {
        shared.read_with(cx, |shared, _| {
            shared.settings.agent_chat.hide_history_after
        })
    };
    assert_eq!(chosen(cx), HistoryAge::FourteenDays);
    for (id, value) in [
        ("agents-history-never", HistoryAge::Never),
        ("agents-history-1", HistoryAge::OneDay),
        ("agents-history-2", HistoryAge::TwoDays),
        ("agents-history-7", HistoryAge::SevenDays),
        ("agents-history-14", HistoryAge::FourteenDays),
    ] {
        click(&page, id, cx);
        assert_eq!(chosen(cx), value, "{id}");
    }
}

#[gpui::test]
fn component_the_send_key_starts_at_enter_and_a_click_picks_ctrl_enter(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    shared.update(cx, |shared, _| shared.folder_open = true);
    let (_, cx) = cx.add_window_view(|_, _| gpui::Empty);
    cx.update(|window, cx| {
        page.update(cx, |page, cx| {
            page.open(SettingsSection::Agents, window, cx)
        });
    });
    let chosen = |cx: &mut VisualTestContext| {
        shared.read_with(cx, |shared, _| shared.settings.agent_chat.send_key)
    };
    assert_eq!(chosen(cx), orin_settings::SendKey::Enter);
    click(&page, "agents-send-ctrl-enter", cx);
    assert_eq!(chosen(cx), orin_settings::SendKey::CtrlEnter);
    click(&page, "agents-send-enter", cx);
    assert_eq!(chosen(cx), orin_settings::SendKey::Enter);
    shared.read_with(cx, |shared, _| {
        assert!(shared.dirty.is_some(), "the choice is saved")
    });
}

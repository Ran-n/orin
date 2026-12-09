/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.201907
+ Revised: 	2026/12/02 16:35:21.201907
*/

//! Settings › Agents › Launch as a component: Add variable makes a row whose typing the settings
//! keep, × takes it away, a bad name stays in the file but isn't usable, and a wrapper that isn't
//! there is outlined once its field is left.

use super::tests::{page, page_with};
use crate::shared::Shared;
use gpui::{Entity, TestAppContext};
use orin_settings::{AgentLaunch, LaunchVariable};

fn launch(shared: &Entity<Shared>, cx: &mut TestAppContext) -> Option<AgentLaunch> {
    shared.read_with(cx, |shared, _| {
        shared.settings.agent_launch.get("claude").cloned()
    })
}

fn type_into(
    page: &Entity<super::SettingsPage>,
    pick: impl Fn(&super::SettingsPage) -> Entity<crate::editor::TextEditor>,
    text: &str,
    cx: &mut TestAppContext,
) {
    let field = page.read_with(cx, |page, _| pick(page));
    field.update(cx, |field, cx| {
        let end = field.buffer().text().len();
        field.replace(0..end, text, cx);
        cx.notify();
    });
    cx.run_until_parked();
}

#[gpui::test]
fn component_a_variable_added_and_typed_is_kept_and_removed_again(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    page.update(cx, |page, cx| page.add_launch_variable(0, cx));
    type_into(
        &page,
        |page| page.launch.agents[0].rows[0].name.clone(),
        "ANTHROPIC_BASE_URL",
        cx,
    );
    type_into(
        &page,
        |page| page.launch.agents[0].rows[0].value.clone(),
        "http://proxy",
        cx,
    );
    let expected = LaunchVariable {
        name: "ANTHROPIC_BASE_URL".into(),
        value: "http://proxy".into(),
    };
    assert_eq!(launch(&shared, cx).unwrap().env, [expected]);
    shared.read_with(cx, |shared, _| assert!(shared.dirty.is_some(), "saved"));
    page.update(cx, |page, cx| page.remove_launch_variable((0, 0), cx));
    assert_eq!(
        launch(&shared, cx),
        None,
        "an agent with nothing set leaves the file"
    );
    page.read_with(cx, |page, _| assert!(page.launch.agents[0].rows.is_empty()));
}

#[gpui::test]
fn component_a_bad_name_is_kept_as_typed_but_not_usable(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    page.update(cx, |page, cx| page.add_launch_variable(0, cx));
    type_into(
        &page,
        |page| page.launch.agents[0].rows[0].name.clone(),
        "1-bad",
        cx,
    );
    let kept = launch(&shared, cx).unwrap();
    assert_eq!(kept.env[0].name, "1-bad");
    assert_eq!(kept.usable().count(), 0);
}

#[gpui::test]
fn component_the_fields_hold_what_the_settings_held(cx: &mut TestAppContext) {
    let mut settings = orin_settings::WorkspaceSettings::default();
    let held = AgentLaunch {
        env: vec![LaunchVariable {
            name: "GEMINI_X".into(),
            value: "1".into(),
        }],
        wrapper: Some("direnv".into()),
    };
    settings.agent_launch.insert("gemini".into(), held);
    let (page, _) = page_with(settings, cx);
    page.read_with(cx, |page, cx| {
        let fields = &page.launch.agents[2];
        let text =
            |field: &Entity<crate::editor::TextEditor>| field.read(cx).buffer().text().to_owned();
        assert_eq!(text(&fields.rows[0].name), "GEMINI_X");
        assert_eq!(text(&fields.rows[0].value), "1");
        assert_eq!(text(&fields.wrapper), "direnv");
    });
}

#[test]
fn unit_the_blocks_are_the_settings_agents() {
    let ids = super::agents::launch_fields::AGENTS.map(|(id, _)| id);
    assert_eq!(ids, orin_settings::AGENT_IDS);
}

#[gpui::test]
fn component_a_wrapper_that_isnt_there_is_outlined_and_a_real_one_isnt(cx: &mut TestAppContext) {
    let (page, shared) = page(cx);
    let missing = std::env::temp_dir().join("no-such-wrapper-orin.exe");
    type_into(
        &page,
        |page| page.launch.agents[1].wrapper.clone(),
        &missing.to_string_lossy(),
        cx,
    );
    page.update(cx, |page, cx| page.check_wrapper(1, cx));
    page.read_with(cx, |page, _| assert!(page.launch.agents[1].wrapper_missing));
    let real = std::env::current_exe().unwrap();
    type_into(
        &page,
        |page| page.launch.agents[1].wrapper.clone(),
        &real.to_string_lossy(),
        cx,
    );
    page.update(cx, |page, cx| page.check_wrapper(1, cx));
    page.read_with(cx, |page, _| {
        assert!(!page.launch.agents[1].wrapper_missing)
    });
    let kept = shared.read_with(cx, |shared, _| {
        shared.settings.agent_launch["codex"].wrapper.clone()
    });
    assert_eq!(kept, Some(real));
}

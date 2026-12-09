/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.502879
+ Revised: 	2026/12/02 16:35:20.502879
*/

//! Settings › Accounts' Sign out: offered on signed-in Claude Code and Codex cards only, asked in
//! place, then typed into the terminal as the agent's own sign-out; Gemini CLI gets its hint.

use super::{AccountsEvent, AccountsSection};
use crate::{
    agent_list::{AgentList, AgentListParts},
    shared::Shared,
};
use gpui::{AppContext, Entity, TestAppContext};
use orin_agents::{
    Provider,
    accounts::{Account, Environment, SignIn},
};
use orin_process::launch::Discovery;
use orin_settings::WorkspaceSettings;
use std::{cell::RefCell, rc::Rc};

type Asked = Rc<RefCell<Vec<AccountsEvent>>>;

/// The section with these accounts, a project open, and the lines it asks the window to type.
fn section(accounts: Vec<Account>, cx: &mut TestAppContext) -> (Entity<AccountsSection>, Asked) {
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let (sender, _receiver) = crate::events::channel();
    let agent_list = cx.new(|_| {
        let mut list = AgentList::new(AgentListParts {
            shared,
            controls: Default::default(),
            sender,
            providers: Vec::new(),
            environment: Environment::current(),
        });
        list.accounts = Some(accounts);
        list
    });
    let section = cx.new(|cx| AccountsSection::new(agent_list, Discovery::Skipped, cx));
    section.update(cx, |section, _| section.project_open = true);
    let asked = Rc::new(RefCell::new(Vec::new()));
    let seen = asked.clone();
    cx.update(|cx| {
        cx.subscribe(&section, move |_, event: &AccountsEvent, _| {
            seen.borrow_mut().push(event.clone())
        })
        .detach()
    });
    (section, asked)
}

fn account(provider: Provider, sign_in: SignIn) -> Account {
    Account {
        provider,
        cli: Some(format!("/tools/{}", provider.cli()).into()),
        sign_in,
    }
}

#[gpui::test]
fn component_only_signed_in_agents_get_a_sign_out_part(cx: &mut TestAppContext) {
    let accounts = vec![
        account(Provider::Claude, SignIn::SignedIn(None)),
        account(Provider::Codex, SignIn::SignedOut),
        account(Provider::Gemini, SignIn::SignedIn(None)),
    ];
    let (section, _) = section(accounts, cx);
    section.update(cx, |section, cx| {
        assert!(section.sign_out_part(Provider::Claude, cx).is_some());
        assert!(
            section.sign_out_part(Provider::Codex, cx).is_none(),
            "signed out"
        );
        assert!(
            section.sign_out_part(Provider::Gemini, cx).is_some(),
            "its hint"
        );
    });
}

#[gpui::test]
fn component_sign_out_asks_first_and_cancel_keeps_the_account(cx: &mut TestAppContext) {
    let (section, asked) = section(vec![account(Provider::Claude, SignIn::SignedIn(None))], cx);
    section.update(cx, |section, cx| {
        section.ask_sign_out(Provider::Claude, cx);
        assert_eq!(section.asking_sign_out, Some(Provider::Claude));
        section.cancel_sign_out(cx);
        assert_eq!(section.asking_sign_out, None);
    });
    assert!(asked.borrow().is_empty(), "nothing was typed");
}

#[gpui::test]
fn component_sign_out_types_the_agents_own_command_and_checks_again(cx: &mut TestAppContext) {
    let accounts = vec![
        account(Provider::Claude, SignIn::SignedIn(None)),
        account(Provider::Codex, SignIn::SignedIn(None)),
    ];
    let (section, asked) = section(accounts, cx);
    section.update(cx, |section, cx| {
        section.ask_sign_out(Provider::Claude, cx);
        section.sign_out(Provider::Claude, cx);
        assert!(
            section.agent_list.read(cx).accounts.is_none(),
            "checked again"
        );
        assert_eq!(section.asking_sign_out, None);
    });
    let lines: Vec<String> = asked
        .borrow()
        .iter()
        .map(|event| match event {
            AccountsEvent::SignIn(line) => line.clone(),
            AccountsEvent::ToolPath(_) => String::new(),
        })
        .collect();
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].contains("claude") && lines[0].ends_with(" auth logout\r"),
        "{}",
        lines[0]
    );
}

#[test]
fn unit_each_agent_signs_out_with_its_own_command() {
    use orin_agents::accounts::sign_out_command_line;
    let codex = sign_out_command_line(Provider::Codex, "/tools/codex".as_ref()).unwrap();
    assert!(codex.ends_with(" logout"), "{codex}");
    let claude = sign_out_command_line(Provider::Claude, "/tools/claude".as_ref()).unwrap();
    assert!(claude.ends_with(" auth logout"), "{claude}");
    assert_eq!(
        sign_out_command_line(Provider::Gemini, "/tools/gemini".as_ref()),
        None
    );
    let sign_in =
        orin_agents::accounts::sign_in_command_line(Provider::Codex, "/tools/codex".as_ref())
            .unwrap();
    assert_eq!(
        codex.split(' ').next(),
        sign_in.split(' ').next(),
        "quoted the same way"
    );
}

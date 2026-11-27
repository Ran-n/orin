// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:13:04.988491
//+ Revised: 	2026/11/27 02:22:08.944192
// -----------------------------------------------------------------------------

//! Settings › Accounts as a component: a sign-in without a project asks nothing of the window.

use super::{
    AccountsEvent, AccountsSection,
    card::{is_missing, sign_in_hint},
};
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

#[test]
fn regression_an_agent_not_checked_yet_is_not_said_to_be_missing() {
    let missing = Account {
        provider: Provider::Codex,
        cli: None,
        sign_in: SignIn::NoCli,
    };
    assert!(sign_in_hint(Provider::Codex, Some(&missing)).starts_with("Install"));
    let unchecked = sign_in_hint(Provider::Codex, None);
    assert!(unchecked.contains("Check again"), "{unchecked}");
    let installed = Account {
        cli: Some("codex".into()),
        ..missing
    };
    let hint = sign_in_hint(Provider::Codex, Some(&installed));
    assert!(hint.contains("in the terminal"), "{hint}");
}

#[test]
fn regression_an_agent_whose_check_failed_is_not_said_to_be_missing() {
    // Each card offered to install its tool beside "Status unknown".
    let account = Account {
        provider: Provider::Codex,
        cli: None,
        sign_in: SignIn::Unknown("The check failed".into()),
    };
    assert!(!is_missing(&account));
    let hint = sign_in_hint(Provider::Codex, Some(&account));
    assert!(hint.contains("Check again"), "{hint}");
}

#[test]
fn unit_an_agent_without_its_tool_is_missing() {
    let account = Account {
        provider: Provider::Codex,
        cli: None,
        sign_in: SignIn::NoCli,
    };
    assert!(is_missing(&account));
}

#[gpui::test]
fn component_without_a_project_a_sign_in_is_not_started(cx: &mut TestAppContext) {
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let (sender, _receiver) = crate::events::channel();
    let agent_list = cx.new(|_| {
        AgentList::new(AgentListParts {
            shared: shared.clone(),
            controls: Default::default(),
            sender,
            providers: Vec::new(),
            environment: Environment::current(),
        })
    });
    let accounts = cx.new(|cx| AccountsSection::new(agent_list, Discovery::Skipped, cx));
    let asked = Rc::new(RefCell::new(Vec::new()));
    let seen = asked.clone();
    cx.update(|cx| {
        cx.subscribe(&accounts, move |_, event: &AccountsEvent, _| {
            seen.borrow_mut().push(event.clone())
        })
        .detach()
    });
    accounts.update(cx, |accounts, cx| accounts.sign_in(Provider::Claude, cx));
    assert!(
        asked.borrow().is_empty(),
        "no project: nothing is typed in a terminal"
    );
}

/// The accounts section over `settings`, with no providers and discovery skipped.
fn section(
    settings: WorkspaceSettings,
    cx: &mut TestAppContext,
) -> (Entity<Shared>, Entity<AccountsSection>) {
    let shared = cx.new(|_| Shared::new(settings, None));
    let (sender, _receiver) = crate::events::channel();
    let agent_list = cx.new(|_| {
        AgentList::new(AgentListParts {
            shared: shared.clone(),
            controls: Default::default(),
            sender,
            providers: Vec::new(),
            environment: Environment::current(),
        })
    });
    let accounts = cx.new(|cx| AccountsSection::new(agent_list, Discovery::Skipped, cx));
    (shared, accounts)
}

#[gpui::test]
fn regression_no_tool_folder_is_added_once_orin_quits(cx: &mut TestAppContext) {
    // A folder picked after the quit began was refused by the closing workspace, whose message
    // then took the banner.
    let (shared, accounts) = section(WorkspaceSettings::default(), cx);
    shared.update(cx, |shared, _| shared.closing = true);
    accounts.update(cx, |accounts, cx| {
        accounts.add_tool_directory(std::path::PathBuf::from("/tools/new"), cx)
    });
    shared.read_with(cx, |shared, _| {
        assert_eq!(shared.error, None);
        assert!(shared.settings.tool_directories.is_empty());
    });
}

#[gpui::test]
fn regression_a_full_list_of_tool_folders_says_why_a_new_one_is_refused(cx: &mut TestAppContext) {
    let full = WorkspaceSettings {
        tool_directories: (0..32)
            .map(|index| std::path::PathBuf::from(format!("/tools/{index}")))
            .collect(),
        ..WorkspaceSettings::default()
    };
    let (shared, accounts) = section(full, cx);
    accounts.update(cx, |accounts, cx| {
        accounts.add_tool_directory(std::path::PathBuf::from("/tools/new"), cx)
    });
    let error = shared.read_with(cx, |shared, _| shared.error.clone());
    assert!(
        error.is_some_and(|text| text.contains("up to 32")),
        "the reason is shown"
    );
    let kept = shared.read_with(cx, |shared, _| shared.settings.tool_directories.len());
    assert_eq!(kept, 32, "nothing was added past the limit");
}

#[gpui::test]
fn unit_a_folder_already_listed_is_not_listed_twice(cx: &mut TestAppContext) {
    let listed = std::path::PathBuf::from("/tools/0");
    let settings = WorkspaceSettings {
        tool_directories: vec![listed.clone()],
        ..WorkspaceSettings::default()
    };
    let (shared, accounts) = section(settings, cx);
    accounts.update(cx, |accounts, cx| accounts.add_tool_directory(listed, cx));
    let kept = shared.read_with(cx, |shared, _| shared.settings.tool_directories.clone());
    assert_eq!(kept.len(), 1);
}

/// The accounts section with Claude's command at `cli` and a project open, and the sign-ins it
/// asks the window to start.
fn signed_out(
    cli: &str,
    cx: &mut TestAppContext,
) -> (Entity<AccountsSection>, Rc<RefCell<Vec<AccountsEvent>>>) {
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
        list.accounts = Some(vec![Account {
            provider: Provider::Claude,
            cli: Some(cli.into()),
            sign_in: SignIn::NoCli,
        }]);
        list
    });
    let accounts = cx.new(|cx| AccountsSection::new(agent_list, Discovery::Skipped, cx));
    accounts.update(cx, |accounts, _| accounts.project_open = true);
    let asked = Rc::new(RefCell::new(Vec::new()));
    let seen = asked.clone();
    cx.update(|cx| {
        cx.subscribe(&accounts, move |_, event: &AccountsEvent, _| {
            seen.borrow_mut().push(event.clone())
        })
        .detach()
    });
    (accounts, asked)
}

#[gpui::test]
fn component_a_sign_in_is_typed_once_and_the_account_is_checked_again(cx: &mut TestAppContext) {
    let (accounts, asked) = signed_out("/tools/claude", cx);
    accounts.update(cx, |accounts, cx| {
        accounts.sign_in(Provider::Claude, cx);
        assert!(accounts.agent_list.read(cx).accounts.is_none(), "forgotten");
        accounts.sign_in(Provider::Claude, cx);
    });
    let asked = asked.borrow();
    let [AccountsEvent::SignIn(command)] = asked.as_slice() else {
        panic!("one sign-in: {}", asked.len());
    };
    assert!(
        command.contains("claude") && command.ends_with('\r'),
        "{command}"
    );
}

#[cfg(windows)]
#[gpui::test]
fn component_a_command_the_terminal_would_change_is_refused_with_a_reason(cx: &mut TestAppContext) {
    use crate::shared::SharedAccess;
    let (accounts, asked) = signed_out("C:/tools/%TEMP%/claude.exe", cx);
    accounts.update(cx, |accounts, cx| {
        accounts.sign_in(Provider::Claude, cx);
        let error = accounts.shared().read(cx).error.clone().unwrap_or_default();
        assert!(error.contains('%'), "{error}");
    });
    assert!(asked.borrow().is_empty());
}

#[gpui::test]
fn regression_no_tool_folder_is_removed_once_orin_quits(cx: &mut TestAppContext) {
    // The final save has its copy of the settings: a removal then would show and be lost.
    let listed = std::path::PathBuf::from("/tools/0");
    let settings = WorkspaceSettings {
        tool_directories: vec![listed.clone()],
        ..WorkspaceSettings::default()
    };
    let (shared, accounts) = section(settings, cx);
    shared.update(cx, |shared, _| shared.closing = true);
    accounts.update(cx, |accounts, cx| {
        accounts.remove_tool_directory(&listed, cx)
    });
    shared.read_with(cx, |shared, _| {
        assert_eq!(shared.settings.tool_directories, [listed]);
        assert!(shared.dirty.is_none(), "nothing to save");
    });
}

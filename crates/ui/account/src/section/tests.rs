/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:28:01.359475
+ Revised: 	2026/12/02 16:35:26.672643
*/

//! The card in each state, drawn in a test window against the stand-in: one row until a form is
//! asked for, the primary button dimmed
//! until the fields meet the service's rules, what is missing said under them, Esc cancelling a
//! request, and the recovery code staying until "I saved it".

use super::{Mode, OrinAccountSection, Panel};
use crate::{
    actions::CloseSettings,
    controls::Controls,
    events::Event,
    orin_account::{AccountService, OrinAccount},
    shared::Shared,
};
use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
use orin_account::{Phase, testing::FakeService};
use orin_credentials::memory::MemoryStore;
use orin_settings::WorkspaceSettings;
use std::{
    sync::{Arc, mpsc},
    time::Duration,
};

const PASSWORD: &str = "correct horse battery";

struct Card<'a> {
    service: FakeService,
    section: Entity<OrinAccountSection>,
    account: Entity<OrinAccount>,
    controls: Controls,
    receiver: mpsc::Receiver<Event>,
    cx: &'a mut VisualTestContext,
}

fn card(cx: &mut TestAppContext) -> Card<'_> {
    let service = FakeService::start();
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let (sender, receiver) = crate::events::channel();
    let parts = AccountService {
        endpoint: service.endpoint(),
        store: Arc::new(MemoryStore::default()),
        device_name: "Test computer".into(),
        cache: None,
    };
    let account = cx.new(|cx| OrinAccount::new(shared, sender, parts, cx));
    let controls = Controls::default();
    let (section, cx) =
        cx.add_window_view(|_, cx| OrinAccountSection::new(account.clone(), controls.clone(), cx));
    cx.run_until_parked();
    Card {
        service,
        section,
        account,
        controls,
        receiver,
        cx,
    }
}

impl Card<'_> {
    /// The rectangle drawn for the control `id`.
    fn bounds(&self, id: &str) -> crate::controls::ControlBounds {
        self.controls
            .borrow()
            .get(id)
            .cloned()
            .unwrap_or_else(|| panic!("{id} is drawn"))
    }

    fn enabled(&self, id: &str) -> Option<bool> {
        self.controls
            .borrow()
            .get(id)
            .map(|control| control.enabled)
    }

    /// Type `text` into the field `pick` names.
    fn type_into(
        &mut self,
        pick: fn(&super::Fields) -> &Entity<crate::editor::TextEditor>,
        text: &str,
    ) {
        let field = self
            .section
            .read_with(self.cx, |section, _| pick(&section.fields).clone());
        self.cx
            .update(|window, cx| field.update(cx, |field, _| window.focus(&field.focus)));
        self.cx.simulate_input(text);
        self.cx.run_until_parked();
    }

    /// The next sign-in or profile answer; the sync's answers on the way are handed over.
    fn next(&mut self) -> Event {
        loop {
            let event = self
                .receiver
                .recv_timeout(Duration::from_secs(10))
                .expect("an answer");
            let Event::OrinSync { generation, answer } = event else {
                return event;
            };
            self.account.update(self.cx, |account, cx| {
                account.sync_answered(generation, answer, cx)
            });
            self.cx.run_until_parked();
        }
    }

    fn deliver(&mut self) {
        let event = self.next();
        let Event::OrinAccount {
            generation,
            outcome,
        } = event
        else {
            panic!("another event came");
        };
        self.account.update(self.cx, |account, cx| {
            account.answered(generation, outcome, cx)
        });
        self.cx.run_until_parked();
    }

    /// Hand the card the next profile answer.
    fn deliver_profile(&mut self) {
        let event = self.next();
        let Event::OrinProfile {
            generation,
            outcome,
        } = event
        else {
            panic!("another event came");
        };
        self.account.update(self.cx, |account, cx| {
            account.profile_answered(generation, outcome, cx)
        });
        self.cx.run_until_parked();
    }

    /// Give the keyboard to the card itself, as a click elsewhere in it would.
    fn leave_the_field(&mut self) {
        let focus = self
            .section
            .read_with(self.cx, |section, _| section.focus.clone());
        self.cx.update(|window, _| {
            window.focus(&focus);
            window.refresh();
        });
        self.cx.run_until_parked();
    }

    fn phase(&mut self) -> Phase {
        self.account
            .read_with(self.cx, |account, _| account.flow().phase())
    }

    fn set_mode(&mut self, mode: Mode) {
        self.section.update(self.cx, |section, cx| {
            section.mode = mode;
            cx.notify();
        });
        self.cx.run_until_parked();
    }
}

#[gpui::test]
fn component_signed_out_the_card_is_one_row_until_a_form_is_asked_for(cx: &mut TestAppContext) {
    let mut card = card(cx);
    assert_eq!(card.enabled("orin-account-mode-sign-in"), Some(true));
    assert_eq!(card.enabled("orin-account-mode-create"), Some(true));
    for closed in [
        "orin-account-username",
        "orin-account-sign-in",
        "orin-account-not-now",
    ] {
        assert_eq!(card.enabled(closed), None, "{closed} waits for the form");
    }
    card.set_mode(Mode::Create);
    assert_eq!(card.enabled("orin-account-create"), Some(false));
    assert_eq!(card.enabled("orin-account-not-now"), Some(true));
    card.type_into(|fields| &fields.password, PASSWORD);
    card.section
        .update(card.cx, |section, cx| section.close_form(cx));
    card.cx.run_until_parked();
    let mode = card.section.read_with(card.cx, |section, _| section.mode);
    assert_eq!(mode, Mode::Offer);
    let password = card.section.read_with(card.cx, |section, cx| {
        section
            .fields
            .password
            .read(cx)
            .masked_text()
            .map(str::to_owned)
    });
    assert_eq!(
        password.as_deref(),
        Some(""),
        "Not now forgets the password"
    );
}

#[gpui::test]
fn component_sign_in_is_dimmed_until_both_fields_are_filled(cx: &mut TestAppContext) {
    let mut card = card(cx);
    card.set_mode(Mode::SignIn);
    assert_eq!(card.enabled("orin-account-sign-in"), Some(false));
    assert_eq!(card.enabled("orin-account-forgot"), Some(true));
    card.type_into(|fields| &fields.username, "orin_user");
    assert_eq!(card.enabled("orin-account-sign-in"), Some(false));
    card.type_into(|fields| &fields.password, "x");
    assert_eq!(card.enabled("orin-account-sign-in"), Some(true));
}

#[gpui::test]
fn component_create_account_waits_for_the_service_s_rules(cx: &mut TestAppContext) {
    let mut card = card(cx);
    card.set_mode(Mode::Create);
    card.type_into(|fields| &fields.username, "orin_user");
    card.type_into(|fields| &fields.password, "too short");
    assert_eq!(card.enabled("orin-account-create"), Some(false));
    card.type_into(|fields| &fields.password, "!");
    assert_eq!(card.enabled("orin-account-create"), Some(true));
}

#[gpui::test]
fn component_creating_shows_the_code_until_it_is_saved(cx: &mut TestAppContext) {
    let mut card = card(cx);
    card.set_mode(Mode::Create);
    card.type_into(|fields| &fields.username, "orin_user");
    card.type_into(|fields| &fields.password, PASSWORD);
    card.cx.simulate_keystrokes("enter");
    assert!(matches!(card.phase(), Phase::Working(_)));
    assert_eq!(card.enabled("orin-account-cancel"), Some(true));
    card.deliver();
    assert_eq!(card.phase(), Phase::RecoveryCode);
    assert_eq!(card.enabled("orin-account-saved-code"), Some(true));
    assert_eq!(card.enabled("orin-account-copy-code"), Some(true));
    card.section.update(card.cx, |section, cx| {
        section.account.update(cx, OrinAccount::saved_code)
    });
    card.cx.run_until_parked();
    card.deliver();
    assert_eq!(
        card.phase(),
        Phase::SignedIn,
        "the devices came after the code was saved"
    );
    assert_eq!(card.enabled("orin-account-sign-out"), Some(true));
    let password = card.section.read_with(card.cx, |section, cx| {
        section
            .fields
            .password
            .read(cx)
            .masked_text()
            .map(str::to_owned)
    });
    assert_eq!(
        password.as_deref(),
        Some(""),
        "the used password was cleared"
    );
}

#[gpui::test]
fn component_esc_cancels_a_running_request(cx: &mut TestAppContext) {
    let mut card = card(cx);
    card.set_mode(Mode::SignIn);
    card.service
        .fail("POST /v1/sessions", orin_account::testing::Fault::Hang);
    card.type_into(|fields| &fields.username, "orin_user");
    card.type_into(|fields| &fields.password, PASSWORD);
    card.cx.simulate_keystrokes("enter");
    assert!(matches!(card.phase(), Phase::Working(_)));
    let focused = card
        .cx
        .update(|window, cx| card.section.read(cx).focus.is_focused(window));
    assert!(focused, "the card has the keyboard while it works");
    card.cx.dispatch_action(CloseSettings);
    card.cx.run_until_parked();
    assert_eq!(card.phase(), Phase::SignedOut);
    assert_eq!(card.enabled("orin-account-sign-in"), Some(true));
}

#[gpui::test]
fn component_a_wrong_password_is_said_in_the_card(cx: &mut TestAppContext) {
    let mut card = card(cx);
    card.set_mode(Mode::SignIn);
    card.service.add_account("orin_user", PASSWORD);
    card.type_into(|fields| &fields.username, "orin_user");
    card.type_into(|fields| &fields.password, "not the password");
    card.cx.simulate_keystrokes("enter");
    card.deliver();
    let notice = card.account.read_with(card.cx, |account, _| {
        account.flow().notice().map(orin_account::Notice::sentence)
    });
    assert_eq!(
        notice.as_deref(),
        Some("The username or password is wrong.")
    );
}

#[gpui::test]
fn component_recovering_asks_for_the_code_and_a_new_password(cx: &mut TestAppContext) {
    let mut card = card(cx);
    let code = card.service.add_account("orin_user", PASSWORD);
    card.set_mode(Mode::Recover);
    assert_eq!(card.enabled("orin-account-back"), Some(true));
    card.type_into(|fields| &fields.username, "orin_user");
    card.type_into(|fields| &fields.code, &code);
    card.type_into(|fields| &fields.new_password, "a brand new password");
    assert_eq!(card.enabled("orin-account-recover"), Some(true));
    card.cx.simulate_keystrokes("enter");
    card.deliver();
    assert_eq!(card.phase(), Phase::RecoveryCode);
}

#[gpui::test]
fn regression_delete_account_stays_open_once_pressed(cx: &mut TestAppContext) {
    let mut card = card(cx);
    card.service.add_account("orin_user", PASSWORD);
    card.set_mode(Mode::SignIn);
    card.type_into(|fields| &fields.username, "orin_user");
    card.type_into(|fields| &fields.password, PASSWORD);
    card.cx.simulate_keystrokes("enter");
    card.deliver();
    card.deliver();
    assert_eq!(card.phase(), Phase::SignedIn);
    // Opening a panel dismisses the last notice, which tells the card the account changed.
    card.section
        .update(card.cx, |section, cx| section.open(Panel::Delete, cx));
    card.cx.run_until_parked();
    let panel = card.section.read_with(card.cx, |section, _| section.panel);
    assert_eq!(panel, Panel::Delete);
    assert_eq!(card.enabled("orin-account-delete-confirm"), Some(false));
}

mod form;
mod profile;
mod rows;
mod sync;
mod unreachable;

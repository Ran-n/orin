// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:28:00.547956
//+ Revised: 	2026/11/30 03:59:40.176846
// -----------------------------------------------------------------------------

//! The Orin account's state in the window: the sign-in's [`Flow`], the [`Profile`] (display name
//! and picture), the thread their requests run on, and what the settings keep so the first frame
//! draws the account: the username, the display name and the picture's revision. Orin makes no
//! request until the user signs in; after that, one at start-up, after the first frame. The
//! profile's own steps are in `profile`.

mod kept;
mod profile;
mod service;
mod sync;
#[cfg(all(test, feature = "test-support"))]
mod tests;
mod thread;

pub use service::AccountService;
pub use sync::now;
pub use thread::AccountThread;

use crate::{
    events::EventSender,
    shared::{Shared, SharedAccess},
};
use gpui::{App, Context, Entity, Subscription, Task};
use orin_account::{
    AccountClient, Call, Flow, Job, Outcome, Profile, Syncer, Worker, preferences::System,
};

pub struct OrinAccount {
    shared: Entity<Shared>,
    sender: EventSender,
    service: AccountService,
    flow: Flow,
    profile: Profile,
    syncer: Syncer,
    /// Raised by a sign-out, so a preferences answer still on its way is dropped.
    sync_generation: u64,
    /// The next tick of the sync: a change to send, a retry, or a layout waiting.
    sync_timer: Option<Task<()>>,
    /// The sync's watch on the settings.
    settings_watch: Option<Subscription>,
    /// Started with the first request.
    thread: Option<AccountThread>,
}

impl SharedAccess for OrinAccount {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl OrinAccount {
    /// The account as the settings left it: signed in by name, or signed out.
    pub fn new(
        shared: Entity<Shared>,
        sender: EventSender,
        service: AccountService,
        cx: &App,
    ) -> Self {
        let settings = &shared.read(cx).settings;
        let syncer = Syncer::new(settings, System::current());
        let kept = settings.account.clone();
        let profile = match kept.username {
            Some(_) => Profile::remembered(kept.display_name, kept.picture_revision),
            None => Profile::default(),
        };
        Self {
            shared,
            sender,
            service,
            flow: Flow::new(kept.username),
            profile,
            syncer,
            sync_generation: 0,
            sync_timer: None,
            settings_watch: None,
            thread: None,
        }
    }

    pub fn flow(&self) -> &Flow {
        &self.flow
    }

    /// The name this computer signs in as.
    pub fn device_name(&self) -> &str {
        &self.service.device_name
    }

    /// The requests at start-up, when the settings remember a sign-in: the kept picture read
    /// from the cache folder, the account checked, and its preferences fetched.
    pub fn check_at_start(&mut self, cx: &mut Context<Self>) {
        if self.flow.signed_in() {
            if let Some(job) = self.profile.at_start() {
                self.send_profile(job, cx);
            }
            self.start(Job::Check, cx);
        }
        self.start_sync(cx);
    }

    /// The signed-in devices, the first time the card is shown signed in.
    pub fn opened(&mut self, cx: &mut Context<Self>) {
        let signed_in = self.flow.phase() == orin_account::Phase::SignedIn;
        if signed_in && self.flow.sessions().is_none() {
            self.start(Job::Sessions, cx);
        }
    }

    /// Run `job`, when the state offers it and Orin isn't quitting; whether it started.
    pub fn start(&mut self, job: Job, cx: &mut Context<Self>) -> bool {
        if self.closing(cx) {
            return false;
        }
        let call = job.call();
        let Ok(generation) = self.flow.start(call) else {
            tracing::warn!(target: "orin::account", call = call.key(), "Account request refused in this state");
            return false;
        };
        let sent = self
            .thread()
            .is_some_and(|thread| thread.send(generation, job));
        if !sent {
            self.flow.cancel();
            self.fail(NO_THREAD, cx);
        }
        cx.notify();
        sent
    }

    /// Give up on the running request (Esc or Cancel): its answer is dropped.
    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.flow.cancel() {
            if let Some(thread) = &self.thread {
                thread.cancel();
            }
            tracing::info!(target: "orin::account", "Account request cancelled");
            cx.notify();
        }
    }

    /// The user saved the recovery code.
    pub fn saved_code(&mut self, cx: &mut Context<Self>) {
        if self.flow.saved_code() {
            self.opened(cx);
            cx.notify();
        }
    }

    /// Forget the last notice.
    pub fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.flow.dismiss();
        cx.notify();
    }

    /// The answer of request `generation`; a late one changes nothing.
    pub fn answered(&mut self, generation: u64, outcome: Outcome, cx: &mut Context<Self>) {
        let signing_in = self.working_on(Call::SignIn);
        let was_signed_in = self.flow.signed_in();
        let account = outcome.answer.account().cloned();
        if !self.flow.answer(generation, outcome) {
            tracing::debug!(target: "orin::account", "A cancelled account request answered");
            return;
        }
        self.follow_flow(account.as_ref(), cx);
        self.remember(cx);
        self.follow_sign_out(cx);
        // A new sign-in lists the devices the card shows at once.
        if signing_in {
            self.opened(cx);
        }
        // And any way of signing in (a new account, a recovery) syncs the preferences.
        if !was_signed_in && self.flow.signed_in() {
            self.start_sync(cx);
        }
        cx.notify();
    }

    /// Whether `call` runs now.
    pub fn working_on(&self, call: Call) -> bool {
        self.flow.phase() == orin_account::Phase::Working(call)
    }

    /// The thread, for the quit to stop.
    pub fn take_thread(&mut self) -> Option<AccountThread> {
        self.thread.take()
    }

    /// The thread, started now when it isn't yet.
    fn thread(&mut self) -> Option<&AccountThread> {
        if self.thread.is_none() {
            let client = AccountClient::new(&self.service.endpoint);
            let worker = Worker::new(client, self.service.store.clone())
                .with_cache(self.service.cache.clone());
            match AccountThread::spawn(worker, self.sender.clone()) {
                Ok(thread) => self.thread = Some(thread),
                Err(error) => {
                    tracing::error!(target: "orin::account", %error, "The account thread didn't start");
                }
            }
        }
        self.thread.as_ref()
    }
}

const NO_THREAD: &str = "Orin couldn't start its account requests. Try again.";

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:52:05.186137
+ Revised: 	2026/12/02 16:35:23.666787
*/

//! What the adapter sends: answers to Orin's requests, updates, and requests of its own.

use super::*;
use crate::{
    AuthMethod, Reopen,
    limits::{id_fits, label},
    permissions,
    reopen::REOPEN_FAILED,
    updates,
};

/// The most ways to sign in that are offered as buttons.
const MAX_AUTH_METHODS: usize = 16;
/// JSON-RPC: the method isn't one this client implements.
const METHOD_NOT_FOUND: i64 = -32601;
const NO_LONGER_OFFERED: &str = "the agent no longer offers to open earlier sessions.";
const INVALID_PERMISSION: &str =
    "The adapter supplied an invalid permission request; Orin cancelled it.";

impl Engine {
    pub(super) fn frame(&mut self, frame: Value) -> Result<()> {
        if let Some(method) = frame["method"].as_str() {
            return self.call(method, &frame);
        }
        let id = frame["id"]
            .as_u64()
            .context("Agent replied with an unknown request id.")?;
        let request = self
            .pending
            .remove(&id)
            .context("Agent replied to an unknown or completed request.")?;
        self.response(request, &frame)
    }

    /// A notification or request from the agent.
    fn call(&mut self, method: &str, frame: &Value) -> Result<()> {
        match method {
            "session/update"
                if self.handing_off() && updates::is_conversation(&frame["params"]) =>
            {
                Ok(())
            }
            "session/update" => updates::apply_or_skip(&mut lock(&self.state), &frame["params"]),
            "session/request_permission" if self.handing_off() => self.refuse_during_handoff(frame),
            "session/request_permission" => self.permission(frame),
            _ => self.unsupported(frame),
        }
    }

    /// The handoff only gives the conversation: nobody is there to approve a tool it asks for.
    fn refuse_during_handoff(&mut self, frame: &Value) -> Result<()> {
        let id = frame
            .get("id")
            .context("Permission request has no request id.")?;
        tracing::info!(target: "orin::agents", "a tool asked for during the handoff was cancelled");
        self.send(protocol::permission_response(id.clone(), None))
    }

    /// Requests get an error back; notifications nobody handles are dropped.
    fn unsupported(&mut self, frame: &Value) -> Result<()> {
        let Some(id) = frame.get("id") else {
            return Ok(());
        };
        let message = "This client method is not supported.";
        self.send(protocol::method_error(
            id.clone(),
            METHOD_NOT_FOUND,
            message,
        ))
    }

    /// Answer every approval still waiting as cancelled.
    pub(super) fn cancel_permissions(&mut self) -> Result<()> {
        let replies = permissions::cancel_all(&mut lock(&self.state))?;
        for reply in replies {
            self.send(reply)?;
        }
        Ok(())
    }

    pub(super) fn initialized(&mut self, result: &Value) -> Result<()> {
        ensure!(
            result["protocolVersion"] == 1,
            "This adapter does not support ACP v1. Install a compatible adapter."
        );
        let methods = result["authMethods"]
            .as_array()
            .into_iter()
            .flatten()
            .take(MAX_AUTH_METHODS)
            .map(auth_method)
            .collect::<Result<Vec<_>>>()?;
        let capabilities = &result["agentCapabilities"]["promptCapabilities"];
        let images = capabilities["image"] == true;
        let embedded = capabilities["embeddedContext"] == true;
        let reopen = Reopen::announced(&result["agentCapabilities"]);
        let mut state = lock(&self.state);
        state.auth_methods = methods;
        state.prompt_images = images;
        state.prompt_embedded = embedded;
        state.reopen = reopen;
        drop(state);
        tracing::debug!(target: "orin::agents", images, embedded, ?reopen, "agent capabilities read");
        self.open_session()
    }

    /// Open the session: a new one, or the earlier one this engine was started to open again.
    pub(super) fn open_session(&mut self) -> Result<()> {
        self.deadline = Some(Instant::now() + NEW_SESSION_TIMEOUT);
        match self.start.clone() {
            Start::New => {
                let id = self.allocate(Request::NewSession);
                self.send(protocol::new_session(&self.cwd, id))
            }
            Start::Load(session) => self.open_again(session, Reopen::Load),
            Start::Resume(session) => self.open_again(session, Reopen::Resume),
        }
    }

    /// Ask for the earlier `session` with `session/load` or `session/resume`. The updates a load
    /// replays carry its id, so the state takes it now; they build the conversation until the
    /// load is answered.
    fn open_again(&mut self, session: String, way: Reopen) -> Result<()> {
        let mut state = lock(&self.state);
        ensure!(state.reopen == way, "{REOPEN_FAILED}{NO_LONGER_OFFERED}");
        state.session_id = Some(session.clone());
        state.replaying = way == Reopen::Load;
        drop(state);
        tracing::info!(target: "orin::agents", ?way, "reopening an earlier agent session");
        if way == Reopen::Load {
            let id = self.allocate(Request::LoadSession);
            self.send(protocol::load_session(&self.cwd, &session, id))
        } else {
            let id = self.allocate(Request::ResumeSession);
            self.send(protocol::resume_session(&self.cwd, &session, id))
        }
    }

    fn permission(&mut self, frame: &Value) -> Result<()> {
        let id = frame
            .get("id")
            .context("Permission request has no request id.")?;
        // Checked and recorded under one lock, so a cancel can't slip in between.
        let received = {
            let mut state = lock(&self.state);
            let cancelling = state.status == AgentStatus::Cancelling;
            (!cancelling).then(|| permissions::receive(&mut state, id, &frame["params"]))
        };
        match received {
            Some(Ok(())) => return Ok(()),
            Some(Err(error)) => {
                lock(&self.state).error = Some(INVALID_PERMISSION.into());
                tracing::warn!(target: "orin::agents", %error, "cancelled an ACP permission request that can't be shown");
            }
            None => {}
        }
        self.send(protocol::permission_response(id.clone(), None))
    }
}

fn auth_method(method: &Value) -> Result<AuthMethod> {
    let id = method["id"]
        .as_str()
        .context("Authentication method has no id.")?;
    ensure!(id_fits(id), "Authentication method has an overlong id.");
    let name = method["name"]
        .as_str()
        .context("Authentication method has no name.")?;
    Ok(AuthMethod {
        id: id.into(),
        name: label(name),
        description: method["description"].as_str().map(label),
    })
}

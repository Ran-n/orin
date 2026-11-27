// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:52:05.186137
//+ Revised: 	2026/11/25 19:50:52.234371
// -----------------------------------------------------------------------------

//! What the adapter sends: answers to Orin's requests, updates, and requests of its own.

use super::*;
use crate::{
    AuthMethod,
    limits::{id_fits, label},
    permissions,
    state::LimitReached,
    updates,
};

/// The most ways to sign in that are offered as buttons.
const MAX_AUTH_METHODS: usize = 16;
/// JSON-RPC: the method isn't one this client implements.
const METHOD_NOT_FOUND: i64 = -32601;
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
            "session/update" => updates::apply_or_skip(&mut lock(&self.state), &frame["params"]),
            "session/request_permission" => self.permission(frame),
            _ => self.unsupported(frame),
        }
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
        lock(&self.state).auth_methods = methods;
        self.open_session()
    }

    pub(super) fn open_session(&mut self) -> Result<()> {
        let id = self.allocate(Request::NewSession);
        self.deadline = Some(Instant::now() + NEW_SESSION_TIMEOUT);
        self.send(protocol::new_session(&self.cwd, id))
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
                lock(&self.state).error = Some(refusal(&error));
                tracing::warn!("cancelled an ACP permission request that can't be shown");
            }
            None => {}
        }
        self.send(protocol::permission_response(id.clone(), None))
    }
}

/// Why a permission request was cancelled, for the user: a limit of the conversation is no fault
/// of the adapter's.
fn refusal(error: &anyhow::Error) -> String {
    if error.is::<LimitReached>() {
        return error.to_string();
    }
    INVALID_PERMISSION.into()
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

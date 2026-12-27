/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 13:37:09.694062
+ Revised: 	2026/12/27 04:04:02.349510
*/

//! What is said when the agent can't be asked for something. Why a session refuses is the
//! session's to say: it knows that a message is too long, or that a request was cancelled.

use crate::texts::message_box as texts;

/// What the conversation says while the agent's session is busy stopping, and what the log says
/// when the session refuses.
pub(super) struct Request {
    pub(super) busy: fn() -> &'static str,
    pub(super) log: &'static str,
}

pub(super) const PROMPT: Request = Request {
    busy: texts::stopping_wait,
    log: "Agent instruction rejected",
};
pub(super) const CANCEL: Request = Request {
    busy: texts::already_stopping,
    log: "Agent cancellation failed",
};
pub(super) const PERMISSION: Request = Request {
    busy: texts::agent_stopping,
    log: "Permission response failed",
};
pub(super) const REVIEW: Request = Request {
    busy: texts::agent_busy,
    log: "A review decision could not reach the agent session",
};
pub(super) const AUTHENTICATE: Request = Request {
    busy: texts::agent_stopping,
    log: "Agent authentication failed",
};

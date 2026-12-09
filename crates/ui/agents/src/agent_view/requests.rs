/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 13:37:09.694062
+ Revised: 	2026/12/02 16:35:29.227920
*/

//! What is said when the agent can't be asked for something. Why a session refuses is the
//! session's to say: it knows that a message is too long, or that a request was cancelled.

/// What the conversation says while the agent's session is busy stopping, and what the log says
/// when the session refuses.
pub(super) struct Request {
    pub(super) busy: &'static str,
    pub(super) log: &'static str,
}

pub(super) const PROMPT: Request = Request {
    busy: "The agent is stopping. Wait before sending another instruction.",
    log: "Agent instruction rejected",
};
pub(super) const CANCEL: Request = Request {
    busy: "The agent is already stopping.",
    log: "Agent cancellation failed",
};
pub(super) const PERMISSION: Request = Request {
    busy: "The agent is stopping.",
    log: "Permission response failed",
};
pub(super) const REVIEW: Request = Request {
    busy: "The agent is busy. Try again in a moment.",
    log: "A review decision could not reach the agent session",
};
pub(super) const AUTHENTICATE: Request = Request {
    busy: "The agent is stopping.",
    log: "Agent authentication failed",
};

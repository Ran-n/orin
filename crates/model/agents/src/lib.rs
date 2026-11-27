// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:35:20.918026
//+ Revised: 	2026/11/24 07:47:18.556005
// -----------------------------------------------------------------------------

//! ACP v1 sessions: structured conversations over owned local subprocesses.

pub mod accounts;
mod activity;
mod engine;
#[cfg(feature = "agent-fixture")]
pub mod fixture;
mod limits;
mod model;
pub mod options;
mod permissions;
mod protocol;
mod provider;
mod run_summary;
mod session;
mod state;
mod summary;
#[cfg(test)]
mod tests;
mod text;
mod tool_status;
mod transport;
mod updates;

pub use activity::{ActivityLine, CallState};
pub use model::{
    AgentMessage, AgentSnapshot, AgentStatus, AuthMethod, MessageRole, PendingPermission,
    PermissionOption, PlanEntry, ToolCall,
};
pub use options::{ConfigChoice, ConfigOption, OptionOutcome, OptionResult, OptionTicket};
pub use provider::{Provider, ProviderStatus};
pub use run_summary::{LIVE_TITLE_LENGTH, RunState, RunSummary, run_summary};
pub use session::AgentSession;
pub use summary::{AgentGroup, TASK_TITLE_LENGTH};
pub use tool_status::STOPPED;

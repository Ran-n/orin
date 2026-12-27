/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:35:20.918026
+ Revised: 	2026/12/27 03:43:36.538159
*/

//! ACP v1 sessions: structured conversations over owned local subprocesses.

pub mod accounts;
mod activity;
mod agent_launch;
pub mod attachments;
mod carry;
pub mod chat_store;
mod engine;
pub mod engine_switch;
#[cfg(feature = "agent-fixture")]
pub mod fixture;
pub mod handoff;
pub mod history;
pub mod image_store;
mod limits;
pub mod line_diff;
pub mod mentions;
mod model;
pub mod model_cache;
pub mod model_probe;
pub mod options;
mod permissions;
mod process_folders;
mod prompt;
mod protocol;
mod provider;
mod reopen;
mod review;
mod session;
mod state;
mod summary;
#[cfg(test)]
mod tests;
mod text;
mod texts;
mod tool_status;
mod transport;
mod updates;
mod words;

pub use activity::{ActivityLine, CallState};
pub use agent_launch::Launch;
pub use attachments::{AttachError, ImageAttachment};
pub use engine_switch::{EngineSwitch, ModelPick, SwitchStep};
pub use mentions::{EmbeddedText, ResourceLink};
pub use model::{
    AgentMessage, AgentSnapshot, AgentStatus, AuthMethod, AvailableCommand, ContextUsage, Cost,
    FailureCause, MessageRole, PendingPermission, PermissionOption, PlanEntry, ToolCall, ToolDiff,
};
pub use model_cache::ModelCache;
pub use model_probe::{ModelProbe, ProbeCommand, ProbeSessions};
pub use options::{ConfigChoice, ConfigOption, OptionOutcome, OptionResult, OptionTicket};
pub use prompt::Prompt;
pub use provider::{Provider, ProviderStatus, STAND_IN_ENV};
pub use reopen::{REOPEN_FAILED, Reopen, Start};
pub use session::AgentSession;
pub use summary::{AgentGroup, TASK_TITLE_LENGTH};
pub use tool_status::STOPPED;
pub use words::{Words, full_sentence, sentence};

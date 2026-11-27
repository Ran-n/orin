// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 02:30:19.679193
//+ Revised: 	2026/11/24 07:47:26.270253
// -----------------------------------------------------------------------------

//! One quiet line for a run of tool calls: "Read 3 files, ran 2 commands, edited 1 file", its
//! state for the dot, how many failed, and what the last call is doing while it runs.

use crate::{
    ToolCall,
    text::first_line,
    tool_status::{FAILED, STOPPED, is_running as is_running_status},
};

/// How long the live call's title may be on the run's line.
pub const LIVE_TITLE_LENGTH: usize = 60;

/// Each kind ACP reports, with its verb for one call and for several (`{}` is the count).
const VERBS: [(&str, &str, &str); 8] = [
    ("read", "read 1 file", "read {} files"),
    ("edit", "edited 1 file", "edited {} files"),
    ("delete", "deleted 1 file", "deleted {} files"),
    ("move", "moved 1 file", "moved {} files"),
    ("search", "searched once", "searched {} times"),
    ("execute", "ran 1 command", "ran {} commands"),
    ("fetch", "fetched 1 page", "fetched {} pages"),
    ("think", "thought once", "thought {} times"),
];
const OTHER: (&str, &str) = ("used 1 tool", "used {} tools");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    /// A call in the run is pending or in progress.
    Running,
    /// None is running and at least one failed.
    Failed,
    /// None is running or failed, and at least one was left unfinished when its turn ended.
    Stopped,
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunSummary {
    /// The counts by kind, first-seen order, first word capitalised.
    pub text: String,
    pub state: RunState,
    pub failed: usize,
    /// The last call's title while it is still running.
    pub live: Option<String>,
}

/// The line for `calls`, the tool calls made between two messages.
pub fn run_summary(calls: &[&ToolCall]) -> RunSummary {
    let failed = calls.iter().filter(|call| call.status == FAILED).count();
    RunSummary {
        text: capitalised(&counts_text(calls)),
        state: run_state(calls, failed),
        failed,
        live: live_title(calls),
    }
}

fn is_running(call: &ToolCall) -> bool {
    is_running_status(&call.status)
}

fn run_state(calls: &[&ToolCall], failed: usize) -> RunState {
    if calls.iter().any(|call| is_running(call)) {
        RunState::Running
    } else if failed > 0 {
        RunState::Failed
    } else if calls.iter().any(|call| call.status == STOPPED) {
        RunState::Stopped
    } else {
        RunState::Done
    }
}

/// The last call's title, while that call is still running.
fn live_title(calls: &[&ToolCall]) -> Option<String> {
    calls
        .last()
        .filter(|call| is_running(call))
        .map(|call| first_line(&call.title, LIVE_TITLE_LENGTH))
}

/// The kinds in first-seen order with how many calls each, as "read 2 files, ran 1 command".
fn counts_text(calls: &[&ToolCall]) -> String {
    let mut counts: Vec<(Option<usize>, usize)> = Vec::new();
    for call in calls {
        let verb = VERBS.iter().position(|(kind, _, _)| *kind == call.kind);
        match counts.iter_mut().find(|(seen, _)| *seen == verb) {
            Some((_, count)) => *count += 1,
            None => counts.push((verb, 1)),
        }
    }
    let phrase = |(verb, count): &(Option<usize>, usize)| {
        let (one, many) = verb.map_or(OTHER, |index| (VERBS[index].1, VERBS[index].2));
        if *count == 1 {
            one.to_owned()
        } else {
            many.replace("{}", &count.to_string())
        }
    };
    counts.iter().map(phrase).collect::<Vec<_>>().join(", ")
}

fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 17:28:11.852735
//+ Revised: 	2026/11/26 07:06:49.019335
// -----------------------------------------------------------------------------

//! What an agent did last, as short lines for a tile: its tool calls by title, with whether each
//! is done, and the first line of each reply, in the order they happened.

use crate::{
    AgentSnapshot, MessageRole, ToolCall, text,
    tool_status::{STOPPED, is_running},
};

/// The most of a reply's first line a tile shows; a longer one is cut, so a minified line of
/// megabytes isn't laid out on every frame.
pub(crate) const LINE_LIMIT: usize = 200;

/// Where a line sits: the message count it follows, then its kind (a reply precedes the calls
/// made after it).
type Place = (usize, u8);
const REPLY_KIND: u8 = 0;
const TOOL_KIND: u8 = 1;
type PlacedLine = (Place, ActivityLine);

/// How far a tool call got.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallState {
    Running,
    /// It completed or failed.
    Done,
    /// Its turn ended with no result for it.
    Stopped,
}

impl CallState {
    fn of(status: &str) -> Self {
        match status {
            STOPPED => Self::Stopped,
            running if is_running(running) => Self::Running,
            _ => Self::Done,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActivityLine {
    /// A tool call by its title.
    Tool { title: String, state: CallState },
    /// The first line of one of the agent's replies.
    Reply(String),
}

impl AgentSnapshot {
    /// The newest `n` lines of activity, oldest first.
    pub fn recent_activity(&self, n: usize) -> Vec<ActivityLine> {
        let mut lines: Vec<PlacedLine> = self.reply_lines().chain(self.tool_lines()).collect();
        // A message comes before the tool calls made once it was said; the sort is stable, so
        // calls made at the same point keep the order they started in.
        lines.sort_by_key(|(place, _)| *place);
        let skip = lines.len().saturating_sub(n);
        lines.into_iter().skip(skip).map(|(_, line)| line).collect()
    }

    /// The first line of each agent reply that has text, placed after that reply.
    fn reply_lines(&self) -> impl Iterator<Item = PlacedLine> + '_ {
        self.messages
            .iter()
            .enumerate()
            .filter(|(_, message)| message.role == MessageRole::Agent)
            .filter_map(|(index, message)| {
                let line = Some(text::first_line(&message.text, LINE_LIMIT))
                    .filter(|line| !line.is_empty())?;
                Some(((index + 1, REPLY_KIND), ActivityLine::Reply(line)))
            })
    }

    /// Each tool call, placed after the messages said before it started.
    fn tool_lines(&self) -> impl Iterator<Item = PlacedLine> + '_ {
        self.tool_calls
            .iter()
            .map(|tool| ((tool.after_message, TOOL_KIND), tool_line(tool)))
    }
}

fn tool_line(tool: &ToolCall) -> ActivityLine {
    ActivityLine::Tool {
        title: tool.title.clone(),
        state: CallState::of(&tool.status),
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 17:28:12.158749
+ Revised: 	2026/12/27 04:04:01.080664
*/

//! Mission control's tiles: one live tile per agent showing what it is doing, so many agents can
//! be watched at once and a question answered without opening the agent. A tile copies its agent
//! at most every [`REFRESH`] while it streams, so a room of busy agents doesn't flood rendering.

#[cfg(all(test, feature = "test-support"))]
mod component_tests;
mod footer;
mod grid;
mod look;
#[cfg(test)]
mod tests;

pub use grid::{elapsed_label, grid_columns};

use crate::{agent_list::model_name, agent_view::AgentView, controls::Controls};
use gpui::{Context, Entity, EventEmitter, Subscription};
use orin_agents::{ActivityLine, AgentStatus, PendingPermission};
use orin_i18n::Language;
use std::time::{Duration, Instant, SystemTime};

/// The soonest a tile shows its agent's news after the last time it did.
const REFRESH: Duration = Duration::from_millis(100);
/// How often a working agent's tile redraws to keep its turn time current.
const CLOCK: Duration = Duration::from_secs(1);
const ACTIVITY_LINES: usize = 4;

/// What a tile shows, copied from its agent.
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    /// The language its words were looked up in.
    language: Language,
    /// "Opus 4.5": the model the session runs, once the engine has said.
    model: Option<String>,
    status: AgentStatus,
    busy: bool,
    /// When the turn under way was started by the user's message.
    turn_started: Option<SystemTime>,
    title: String,
    lines: Vec<ActivityLine>,
    files: usize,
    permission: Option<Asked>,
    error: Option<String>,
}

/// The approval a tile asks for, with what it would run and touch, a line each.
#[derive(Clone, Debug, PartialEq)]
struct Asked {
    request: PendingPermission,
    details: Vec<String>,
    /// How many of those lines come after the first, the one the tile has room for.
    more: usize,
}

impl Asked {
    /// The first approval `view`'s agent waits on.
    fn first_of(view: &AgentView) -> Option<Self> {
        let request = view.snapshot.pending_permissions.first()?.clone();
        Some(Self {
            details: view.request_lines(&request),
            more: view.request_line_count(&request).saturating_sub(1),
            request,
        })
    }
}

impl Shown {
    fn of(view: &AgentView) -> Self {
        let snapshot = &view.snapshot;
        let error = (snapshot.status == AgentStatus::Failed)
            .then(|| snapshot.error.clone().or_else(|| view.error.clone()))
            .flatten()
            .map(|error| error.lines().next().unwrap_or_default().to_owned());
        Self {
            language: orin_i18n::current(),
            model: model_name(snapshot),
            status: snapshot.status,
            busy: snapshot.is_busy(),
            turn_started: snapshot.turn_started().filter(|_| snapshot.is_busy()),
            title: snapshot
                .task_title()
                .unwrap_or_else(|| crate::texts::tiles::no_task().to_owned()),
            lines: snapshot.recent_activity(ACTIVITY_LINES),
            files: snapshot.changed_files.len(),
            permission: Asked::first_of(view),
            error,
        }
    }
}

/// Asks the window to open this tile's agent in a tab of its own.
pub struct OpenTile;

pub struct AgentTile {
    pub agent: Entity<AgentView>,
    /// The agent's place among the sessions, which names the tile's controls.
    pub index: usize,
    /// The session has news the user hasn't seen: a dot in the tile's corner.
    pub unread: bool,
    controls: Controls,
    shown: Shown,
    refreshed: Instant,
    /// A refresh is already waiting for [`REFRESH`] to pass.
    waiting: bool,
    /// The turn clock is running: the tile redraws every [`CLOCK`] while the agent works.
    ticking: bool,
    _agent_changes: Subscription,
}

impl EventEmitter<OpenTile> for AgentTile {}

impl AgentTile {
    pub fn new(
        agent: Entity<AgentView>,
        index: usize,
        controls: Controls,
        cx: &mut Context<Self>,
    ) -> Self {
        let shown = Shown::of(agent.read(cx));
        let agent_changes = cx.observe(&agent, |tile, _, cx| tile.agent_changed(cx));
        Self {
            agent,
            index,
            unread: false,
            controls,
            shown,
            refreshed: Instant::now(),
            waiting: false,
            ticking: false,
            _agent_changes: agent_changes,
        }
    }

    /// Show the agent's news now, or once [`REFRESH`] has passed since the last time.
    fn agent_changed(&mut self, cx: &mut Context<Self>) {
        let wait = REFRESH.saturating_sub(self.refreshed.elapsed());
        if wait.is_zero() {
            self.refresh(cx);
        } else {
            self.refresh_after(wait, cx);
        }
    }

    /// Say what is shown in the language in use, when another was chosen since it was copied.
    fn follow_language(&mut self, cx: &Context<Self>) {
        if self.shown.language != orin_i18n::current() {
            self.shown = Shown::of(self.agent.read(cx));
        }
    }

    fn refresh_after(&mut self, wait: Duration, cx: &mut Context<Self>) {
        if self.waiting {
            return;
        }
        self.waiting = true;
        cx.spawn(async move |tile, cx| {
            cx.background_executor().timer(wait).await;
            let refreshed = tile.update(cx, |tile, cx| {
                tile.waiting = false;
                tile.refresh(cx);
            });
            if let Err(error) = refreshed {
                tracing::debug!(target: "orin::desktop", %error, "tile closed before its refresh");
            }
        })
        .detach();
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let shown = Shown::of(self.agent.read(cx));
        if shown != self.shown {
            self.shown = shown;
            cx.notify();
        }
        self.refreshed = Instant::now();
        if self.shown.busy && !self.ticking {
            self.start_clock(cx);
        }
    }

    /// Redraw every [`CLOCK`] while the agent works, so its turn time moves when nothing else does.
    fn start_clock(&mut self, cx: &mut Context<Self>) {
        self.ticking = true;
        cx.spawn(async move |tile, cx| {
            loop {
                cx.background_executor().timer(CLOCK).await;
                let ticked = tile.update(cx, |tile, cx| {
                    tile.ticking = tile.shown.busy;
                    cx.notify();
                    tile.ticking
                });
                match ticked {
                    Ok(true) => {}
                    Ok(false) => break,
                    Err(error) => {
                        tracing::debug!(target: "orin::desktop", %error, "tile closed while its clock ran");
                        break;
                    }
                }
            }
        })
        .detach();
    }
}

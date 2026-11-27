// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 09:27:57.558930
//+ Revised: 	2026/11/23 11:00:23.981338
// -----------------------------------------------------------------------------

//! Redraws for new conversation text, at most one per `FRAME`. A streaming agent can send a
//! hundred chunks a second, and each redraw draws the whole window; the text is kept up to date on
//! every chunk, and drawn as often as reading it needs.
//!
//! Doesn't own: taking in the snapshot (`agent_view.rs`).

#[cfg(test)]
mod tests;

use super::AgentView;
use gpui::{Context, Task};
use std::time::{Duration, Instant};

/// The shortest time between two redraws for new text: 20 a second, smooth for text arriving in
/// words, and what keeps one streaming agent within its CPU budget (`docs/design-decisions.md`, row 8): each frame draws the
/// whole window.
pub const FRAME: Duration = Duration::from_millis(50);

/// When new text was last drawn, and the redraw waiting for `FRAME` to pass.
#[derive(Default)]
pub struct Redraw {
    last: Option<Instant>,
    waiting: Option<Task<()>>,
}

/// How long a redraw asked for at `now` waits, when the last one was at `last`; `None` draws at
/// once.
pub fn wait_before(last: Option<Instant>, now: Instant) -> Option<Duration> {
    let since = now.saturating_duration_since(last?);
    (since < FRAME).then(|| FRAME - since)
}

impl AgentView {
    /// Draw the new text now, or once `FRAME` has passed since the last time; several requests in
    /// one frame draw once.
    pub(super) fn redraw_soon(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let Some(wait) = wait_before(self.redraw.last, now) else {
            self.redraw.last = Some(now);
            cx.notify();
            return;
        };
        if self.redraw.waiting.is_some() {
            return;
        }
        self.redraw.waiting = Some(cx.spawn(async move |view, cx| {
            cx.background_executor().timer(wait).await;
            let drawn = view.update(cx, |view, cx| {
                view.redraw.waiting = None;
                view.redraw.last = Some(Instant::now());
                cx.notify();
            });
            if drawn.is_err() {
                tracing::debug!(target: "orin::agents", "conversation closed before its redraw");
            }
        }));
    }
}

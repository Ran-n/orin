// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 09:27:57.202376
//+ Revised: 	2026/11/23 11:00:24.141638
// -----------------------------------------------------------------------------

//! The working dot's pulse, in steps: eight opacities over a 1.4 s cycle, each held until a timer
//! redraws the list. A GPUI animation would ask for a frame on every refresh of the display (144
//! a second on a fast one), and each frame draws the whole window, which kept a streaming agent
//! over its CPU budget. The timer runs only while a session works.
//!
//! Doesn't own: the dot itself (`view/row.rs`) or reduced motion (`motion`).

#[cfg(test)]
mod tests;

use super::AgentList;
use crate::motion::reduce_motion;
use gpui::{Context, Task};
use orin_agents::AgentGroup;
use std::{
    sync::OnceLock,
    time::{Duration, Instant},
};

/// One full pulse, dim to bright and back.
const CYCLE: Duration = Duration::from_millis(1400);
/// Steps in one cycle; the list is redrawn once per step.
const STEPS: u32 = 8;
const DIMMEST: f32 = 0.35;
/// A list drawn this recently is being redrawn by something else; see `redrawn_anyway`.
const BUSY: Duration = Duration::from_millis(60);

/// How long each step is held.
pub fn step() -> Duration {
    CYCLE / STEPS
}

/// How long until the pulse's next step, on the clock every dot shares.
fn until_next_step() -> Duration {
    let into_step = clock().elapsed().as_nanos() % step().as_nanos();
    step() - Duration::from_nanos(into_step as u64)
}

/// The dot's opacity `elapsed` into the pulse: from `DIMMEST` up to 1 and back, in `STEPS` steps.
pub fn opacity(elapsed: Duration) -> f32 {
    let into_cycle = elapsed.as_millis() % CYCLE.as_millis();
    let index = (into_cycle / step().as_millis()) as u32;
    let half = STEPS / 2;
    let rise = if index <= half { index } else { STEPS - index };
    DIMMEST + (1.0 - DIMMEST) * rise as f32 / half as f32
}

/// The opacity for the moment the list is drawn; every working dot shares one clock, so they pulse
/// together.
pub fn opacity_now() -> f32 {
    opacity(clock().elapsed())
}

/// When the pulse began; its steps are counted from here.
fn clock() -> Instant {
    static START: OnceLock<Instant> = OnceLock::new();
    *START.get_or_init(Instant::now)
}

/// Whether a list last drawn at `drawn` is being redrawn often by something else (a streaming
/// reply), so its next frame, at most `BUSY` away, shows the new step without asking for one.
pub fn redrawn_anyway(drawn: Option<Instant>, now: Instant) -> bool {
    drawn.is_some_and(|drawn| now.saturating_duration_since(drawn) < BUSY)
}

impl AgentList {
    /// Whether any session's dot pulses: it is working and motion isn't reduced.
    fn pulsing(&self, cx: &Context<Self>) -> bool {
        !reduce_motion()
            && self
                .agents
                .iter()
                .any(|tab| tab.view.read(cx).snapshot.status.group() == AgentGroup::Working)
    }

    /// Start the pulse's timer when a session starts working; it stops itself once none is.
    pub(super) fn keep_pulsing(&mut self, cx: &mut Context<Self>) {
        if self.pulse.is_some() || !self.pulsing(cx) {
            return;
        }
        self.pulse = Some(cx.spawn(async move |list, cx| {
            loop {
                cx.background_executor().timer(until_next_step()).await;
                let still = list.update(cx, Self::pulse_step);
                if !matches!(still, Ok(true)) {
                    break;
                }
            }
        }));
    }

    /// One step of the pulse: redraw the dots, or end the timer once no session works.
    fn pulse_step(&mut self, cx: &mut Context<Self>) -> bool {
        let still = self.pulsing(cx);
        if still && !redrawn_anyway(self.drawn, Instant::now()) {
            cx.notify();
        } else if !still {
            self.pulse = None;
        }
        still
    }
}

/// The running timer, kept so dropping the list stops it.
pub type Pulse = Option<Task<()>>;

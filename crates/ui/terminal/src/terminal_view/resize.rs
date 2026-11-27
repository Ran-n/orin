// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:29:26.530720
//+ Revised: 	2026/11/26 10:09:45.003954
// -----------------------------------------------------------------------------

//! Telling the shell the size of its pane, and telling it later while it is too busy to listen.

use super::{ScreenSync, TerminalView};
use gpui::{Context, Entity};

pub(super) const RESIZE_FAILED: &str = "The terminal could not take the new size of its pane.";

/// How telling the shell its size went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Resized {
    Told,
    /// Its input is full: the size waits.
    Busy,
    Failed,
}

/// Note how telling the shell it is `wanted` large went. A busy one is told later; any other
/// failure isn't retried on every frame, only when the pane changes size again.
fn settle_resize<E: std::fmt::Display>(
    sync: &mut ScreenSync,
    wanted: (u16, u16),
    result: Result<bool, E>,
) -> Resized {
    let resized = match result {
        Ok(false) => return Resized::Busy,
        Ok(true) => Resized::Told,
        Err(error) => {
            tracing::warn!(target: "orin::terminal", %error, "Terminal resize failed");
            Resized::Failed
        }
    };
    sync.dimensions = wanted;
    sync.wanted = None;
    resized
}

impl TerminalView {
    /// Tell the shell the size its pane now has, when it still has to be told. A session in use
    /// elsewhere is told at a later poll.
    pub(super) fn resize_session(&mut self, cx: &mut Context<Self>) {
        let Some(wanted) = self.sync.wanted else {
            return;
        };
        let Ok(session) = self.session.try_lock() else {
            return;
        };
        let result = session.try_resize(wanted.0, wanted.1);
        drop(session);
        match settle_resize(&mut self.sync, wanted, result) {
            Resized::Busy => {}
            Resized::Told if self.resize_notice.is_some() => self.say_of_resize(None, cx),
            Resized::Told => {}
            Resized::Failed => self.say_of_resize(Some(RESIZE_FAILED), cx),
        }
    }

    /// Show `notice`, or that there is nothing left to say. The pane is measured while it is
    /// drawn, when a redraw can't be asked for, so it is asked for once that is done.
    pub(super) fn say_of_resize(&mut self, notice: Option<&'static str>, cx: &mut Context<Self>) {
        self.resize_notice = notice;
        let view: Entity<Self> = cx.entity();
        cx.defer(move |cx| view.update(cx, |_, cx| cx.notify()));
    }
}

#[cfg(test)]
mod tests {
    use super::{Resized, ScreenSync, settle_resize};

    const WANTED: (u16, u16) = (30, 100);

    /// A shell whose pane has just become `WANTED` large.
    fn waiting() -> ScreenSync {
        ScreenSync {
            wanted: Some(WANTED),
            ..ScreenSync::taken_at(0)
        }
    }

    #[test]
    fn regression_a_failed_resize_is_not_retried_every_frame() {
        // It was asked again on each frame and warned on each, until the pane changed size.
        let mut sync = waiting();
        let failed = settle_resize(&mut sync, WANTED, Err("the session ended"));
        assert_eq!(failed, Resized::Failed);
        assert_eq!((sync.dimensions, sync.wanted), (WANTED, None));
    }

    #[test]
    fn regression_a_size_a_busy_shell_could_not_take_waits() {
        // It counted as told, so the shell kept the old size until the pane changed again.
        let mut sync = waiting();
        let before = sync.dimensions;
        let busy = settle_resize(&mut sync, WANTED, Ok::<_, &str>(false));
        assert_eq!(busy, Resized::Busy);
        assert_eq!((sync.dimensions, sync.wanted), (before, Some(WANTED)));
        let told = settle_resize(&mut sync, WANTED, Ok::<_, &str>(true));
        assert_eq!(told, Resized::Told);
        assert_eq!((sync.dimensions, sync.wanted), (WANTED, None));
    }
}

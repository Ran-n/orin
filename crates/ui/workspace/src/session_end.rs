// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:09:54.030492
//+ Revised: 	2026/11/25 19:51:10.005304
// -----------------------------------------------------------------------------

//! The end of the user's session (sign-out, shutdown, restart): unsaved edits hold it back as
//! they hold a quit, and otherwise Orin stops its sessions and saves before the system ends it.
//!
//! GPUI passes neither of Windows' two messages on, so the window's procedure is wrapped in one
//! that answers them and hands everything else through. On Linux and macOS the application is
//! told to quit, by a signal or by the system, which the window isn't asked about either.

#[cfg(test)]
mod tests;
#[cfg(windows)]
mod windows;

use crate::workspace::Workspace;
use gpui::{AsyncWindowContext, Context, WeakEntity, Window};
use std::cell::BorrowMutError;

/// What the session's end asks of the window, answered on its thread.
struct SessionEnd {
    view: WeakEntity<Workspace>,
    window: AsyncWindowContext,
}

#[cfg_attr(
    not(any(windows, test)),
    expect(dead_code, reason = "only Windows asks the window")
)]
impl SessionEnd {
    /// Whether the session may end now. Asked in the middle of other work, nothing is known about
    /// unsaved edits, so it may not: the user can ask again.
    fn may_end(&self) -> bool {
        let mut window = self.window.clone();
        let answer = window.update(|window, cx| {
            let answer = self.view.update(cx, |view, cx| view.session_may_end(cx));
            window.refresh();
            answer
        });
        match answer {
            Ok(Ok(may_end)) => may_end,
            Err(error) if error.is::<BorrowMutError>() => {
                tracing::warn!(target: "orin::exit", %error, "Session end asked while the window was busy");
                false
            }
            // The window is gone: there is nothing left to lose.
            Ok(Err(error)) | Err(error) => {
                tracing::debug!(target: "orin::exit", %error, "Session ends after the workspace closed");
                true
            }
        }
    }

    /// The session is ending: stop and save before returning.
    fn end(&self) {
        let mut window = self.window.clone();
        let ended = window.update(|_, cx| self.view.update(cx, |view, cx| view.end_session(cx)));
        if let Err(error) = ended.and_then(|ended| ended) {
            tracing::warn!(target: "orin::exit", %error, "Session ended without a cleanup");
        }
    }
}

impl Workspace {
    /// Answer the system when the user's session is about to end, or it ends Orin itself.
    pub fn shut_down_on_session_end(window: &Window, cx: &mut Context<Self>) {
        Self::stop_when_the_app_quits(cx);
        #[cfg(windows)]
        {
            let session_end = SessionEnd {
                view: cx.weak_entity(),
                window: window.to_async(cx),
            };
            if let Err(error) = windows::watch_window(window, session_end) {
                tracing::error!(target: "orin::exit", error, "Session end is not watched");
            }
        }
        // macOS quits the application without asking the window, and Linux desktops send
        // SIGTERM; neither can be refused, so unsaved edits are kept as at the end of a session.
        #[cfg(unix)]
        {
            let _ = window;
            if let Err(error) = orin_process::quit_signal::watch() {
                tracing::error!(target: "orin::exit", %error, "Signals to quit are not watched");
            }
        }
    }
}

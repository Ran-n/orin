/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 02:28:17.212582
+ Revised: 	2026/12/27 03:43:36.408547
*/

//! The engine's loop: sleep until an event or the adapter's overdue answer, then act on it.

use super::*;
use crate::OptionOutcome;

/// Whether the loop goes on after an event.
enum Flow {
    Continue,
    Stop,
}

impl Engine {
    pub(super) fn event_loop(&mut self) -> Result<()> {
        while !self.shutdown.load(Ordering::Acquire) {
            self.check_deadline()?;
            let flow = match self.next_event() {
                Ok(event) => self.handle(event)?,
                Err(RecvTimeoutError::Disconnected) => Flow::Stop,
                // The deadline check fails the session for the overdue answer.
                Err(RecvTimeoutError::Timeout) => Flow::Continue,
            };
            // The event may have changed what the window shows.
            orin_process::wake::signal();
            if matches!(flow, Flow::Stop) {
                break;
            }
        }
        Ok(())
    }

    fn check_deadline(&self) -> Result<()> {
        ensure!(
            self.deadline
                .is_none_or(|deadline| Instant::now() < deadline),
            Words::new(adapter::late)
        );
        Ok(())
    }

    /// Sleep until an event, or until the adapter's answer is overdue.
    fn next_event(&self) -> Result<Event, RecvTimeoutError> {
        match self.deadline {
            Some(deadline) => self
                .events
                .recv_timeout(deadline.saturating_duration_since(Instant::now())),
            None => self
                .events
                .recv()
                .map_err(|_| RecvTimeoutError::Disconnected),
        }
    }

    fn handle(&mut self, event: Event) -> Result<Flow> {
        let stopping = self.shutdown.load(Ordering::Acquire);
        match event {
            Event::Frame(frame) => self.frame(frame)?,
            // A refused answer or option change is reported; the session stays usable.
            Event::Control(control @ Control::Permission(..)) => {
                self.soft_control(control);
            }
            Event::Control(Control::SetConfig(change)) => self.soft_option(change),
            Event::Control(control) => self.control(control)?,
            Event::TransportError(error) => bail!(error),
            Event::Eof => bail!(Words::new(adapter::output_closed)),
            Event::Exited(code) if !stopping => bail!(adapter_exited(code)),
            Event::Exited(_) | Event::Stop => return Ok(Flow::Stop),
        }
        Ok(Flow::Continue)
    }

    /// Send an option change; one that can't be sent is recorded as refused.
    fn soft_option(&mut self, change: OptionChange) {
        let ticket = change.ticket;
        if !self.soft_control(Control::SetConfig(change)) {
            lock(&self.state).record_option(ticket, OptionOutcome::Refused);
        }
    }

    /// Run a control whose refusal leaves the session usable, showing the refusal; `true` when it
    /// was sent.
    fn soft_control(&mut self, control: Control) -> bool {
        let sent = self.control(control);
        if let Err(error) = &sent {
            tracing::warn!(target: "orin::agents", "agent control refused");
            lock(&self.state).error = Some(sentence(error));
        }
        sent.is_ok()
    }
}

/// The failure shown when the adapter exits while the session is still running.
fn adapter_exited(code: Option<i32>) -> Words {
    code.map_or_else(
        || Words::new(adapter::exited_by_signal),
        |code| Words::new(move || adapter::exited(code)),
    )
}

#[cfg(test)]
mod tests {
    use super::adapter_exited;

    #[test]
    fn unit_an_adapter_that_exits_is_named_with_its_exit_code() {
        let message = adapter_exited(Some(17)).to_string();
        assert!(message.contains("exited (17)"), "{message}");
        assert!(message.contains("start a new session"), "{message}");
    }

    #[test]
    fn unit_an_adapter_stopped_by_a_signal_is_reported_as_one() {
        let message = adapter_exited(None).to_string();
        assert!(message.contains("exited (signal)"), "{message}");
    }
}

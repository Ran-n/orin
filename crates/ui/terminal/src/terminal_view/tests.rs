// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:19:28.021810
//+ Revised: 	2026/11/26 10:09:45.060527
// -----------------------------------------------------------------------------

//! What a terminal view tells the person, and the input it keeps for a busy shell.

use super::*;
use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};

#[test]
fn regression_a_paste_larger_than_one_write_is_sent_in_several() {
    // Anything over 64 KiB was refused as if the shell were busy.
    let text: Vec<u8> = (0..200_000_u32).map(|index| index as u8).collect();
    let mut pending = text.clone();
    let mut sent = Vec::new();
    write_chunks::<()>(&mut pending, |chunk| {
        assert!(chunk.len() <= MAX_WRITE_BYTES);
        sent.extend_from_slice(chunk);
        Ok(true)
    })
    .unwrap();
    assert!(pending.is_empty());
    assert_eq!(sent, text);
}

#[test]
fn unit_input_a_busy_shell_doesnt_take_waits_in_order() {
    let mut pending = vec![7; MAX_WRITE_BYTES + 10];
    let mut taken = 0;
    write_chunks::<()>(&mut pending, |_| {
        taken += 1;
        Ok(taken == 1)
    })
    .unwrap();
    assert_eq!(pending.len(), 10);
    assert!(write_chunks(&mut pending, |_| Err("ended")).is_err());
}

/// A view of a real shell, stopped again by [`stop`].
pub(crate) fn view(cx: &mut TestAppContext) -> (Entity<TerminalView>, &mut VisualTestContext) {
    let session = Session::spawn_shell(&std::env::temp_dir(), 24, 80).unwrap();
    let session = Arc::new(Mutex::new(session));
    let (_, window) = cx.add_window_view(|_, _| gpui::Empty);
    let view = window.update(|_, cx| {
        cx.new(|cx| TerminalView::new(session, Controls::default(), "terminal".into(), cx))
    });
    (view, window)
}

impl TerminalView {
    /// What waits for a busy shell, taken away from it.
    pub(crate) fn take_waiting(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.pending_input)
    }
}

pub(crate) fn stop(view: &Entity<TerminalView>, cx: &mut VisualTestContext) {
    let session = view.read_with(cx, |view, _| view.session.clone());
    session.lock().unwrap().stop().unwrap();
}

#[gpui::test]
fn regression_a_failed_session_says_so(cx: &mut TestAppContext) {
    // The failure was kept in the snapshot and never shown.
    let (view, cx) = view(cx);
    view.update(cx, |view, _| {
        assert_eq!(view.notice(), None);
        view.snapshot.error = Some("os error 6".into());
        assert_eq!(view.notice().as_deref(), Some(SESSION_FAILED));
        view.error = Some(INPUT_FULL.into());
        assert_eq!(view.notice().as_deref(), Some(INPUT_FULL));
    });
    stop(&view, cx);
}

#[gpui::test]
fn component_input_too_large_to_keep_is_refused_with_the_reason(cx: &mut TestAppContext) {
    let (view, cx) = view(cx);
    view.update(cx, |view, cx| {
        view.send(&vec![b' '; MAX_PENDING_INPUT + 1], cx);
        assert_eq!(view.notice().as_deref(), Some(INPUT_TOO_LARGE));
        assert!(!view.catching_up());
    });
    stop(&view, cx);
}

#[gpui::test]
fn regression_a_size_the_session_could_not_take_is_told_at_a_later_poll(cx: &mut TestAppContext) {
    // Only another frame tried again, and nothing asked for one.
    let (view, cx) = view(cx);
    let session = view.read_with(cx, |view, _| view.session.clone());
    let busy = session.lock().unwrap();
    view.update(cx, |view, cx| {
        view.sync.wanted = Some((30, 100));
        view.poll(cx);
        assert!(view.catching_up(), "the size still waits");
    });
    drop(busy);
    view.update(cx, |view, cx| {
        view.poll(cx);
        assert_eq!(view.sync.dimensions, (30, 100));
        assert!(!view.catching_up());
    });
    stop(&view, cx);
}

#[gpui::test]
fn regression_a_failed_resize_stays_said_after_the_next_key(cx: &mut TestAppContext) {
    // Both shared one notice, and the next keystroke the shell took cleared the resize warning.
    let (view, cx) = view(cx);
    view.update(cx, |view, cx| {
        view.say_of_resize(Some(resize::RESIZE_FAILED), cx);
        view.send(b" ", cx);
        assert_eq!(view.notice().as_deref(), Some(resize::RESIZE_FAILED));
    });
    stop(&view, cx);
}

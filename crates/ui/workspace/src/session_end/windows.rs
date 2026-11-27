// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:10:05.433899
//+ Revised: 	2026/11/24 07:51:46.916226
// -----------------------------------------------------------------------------

//! Windows' two session messages, taken from in front of the window's own procedure.

use super::SessionEnd;
use gpui::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{cell::RefCell, rc::Rc};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    UI::WindowsAndMessaging::{
        CallWindowProcW, DefWindowProcW, GWLP_WNDPROC, GetWindowLongPtrW, SetWindowLongPtrW,
        WM_ENDSESSION, WM_NCDESTROY, WM_QUERYENDSESSION, WNDPROC,
    },
};

/// What answers the two messages; the window's, or a test's.
pub(super) struct Answers {
    pub may_end: Box<dyn Fn() -> bool>,
    pub end: Box<dyn Fn()>,
}

/// The watched window, the procedure it had, and what answers for it.
struct Watched {
    hwnd: HWND,
    previous: WNDPROC,
    answers: Answers,
}

thread_local! {
    /// Orin has one window; its messages arrive on the thread that made it.
    static WATCHED: RefCell<Option<Rc<Watched>>> = const { RefCell::new(None) };
}

pub(super) fn watch_window(window: &Window, session_end: SessionEnd) -> Result<(), &'static str> {
    let handle = HasWindowHandle::window_handle(window).map_err(|_| "no window handle")?;
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return Err("not a Win32 window");
    };
    let session_end = Rc::new(session_end);
    let ending = session_end.clone();
    let answers = Answers {
        may_end: Box::new(move || session_end.may_end()),
        end: Box::new(move || ending.end()),
    };
    watch(handle.hwnd.get() as HWND, answers)
}

/// Put [`procedure`] before the window's own.
pub(super) fn watch(hwnd: HWND, answers: Answers) -> Result<(), &'static str> {
    // SAFETY: a window of this thread, whose messages are delivered only once this returns.
    let previous = unsafe { GetWindowLongPtrW(hwnd, GWLP_WNDPROC) };
    if previous == 0 {
        return Err("the window has no procedure");
    }
    // SAFETY: the value Windows gave for `GWLP_WNDPROC`, to be passed only to
    // `CallWindowProcW`, as its documentation asks.
    let previous = unsafe { std::mem::transmute::<isize, WNDPROC>(previous) };
    let watched = Watched {
        hwnd,
        previous,
        answers,
    };
    WATCHED.with(|slot| slot.replace(Some(Rc::new(watched))));
    // SAFETY: a procedure of this module with the signature Windows calls.
    let set = unsafe { SetWindowLongPtrW(hwnd, GWLP_WNDPROC, procedure as *const () as isize) };
    if set == 0 {
        WATCHED.with(RefCell::take);
        return Err("the window's procedure could not be replaced");
    }
    Ok(())
}

unsafe extern "system" fn procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // Cloned out, so answering may let more messages in.
    let watched = WATCHED.with(|slot| slot.borrow().clone());
    let Some(watched) = watched.filter(|watched| watched.hwnd == hwnd) else {
        // SAFETY: what every window procedure does with a message it has no answer for.
        return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
    };
    if let Some(answer) = watched.answer(message, wparam) {
        return answer;
    }
    if message == WM_NCDESTROY {
        WATCHED.with(RefCell::take);
    }
    // SAFETY: the procedure this window had, with the message it was sent.
    unsafe { CallWindowProcW(watched.previous, hwnd, message, wparam, lparam) }
}

impl Watched {
    /// The answer to one of the two messages, or `None` for any other.
    fn answer(&self, message: u32, wparam: WPARAM) -> Option<LRESULT> {
        match message {
            WM_QUERYENDSESSION => Some(LRESULT::from((self.answers.may_end)())),
            WM_ENDSESSION => {
                // Zero means another program held the session back after all.
                if wparam != 0 {
                    (self.answers.end)();
                }
                Some(0)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Answers, watch};
    use std::{cell::Cell, rc::Rc};
    use windows_sys::Win32::{
        Foundation::HWND,
        UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, GetWindowTextLengthW, HWND_MESSAGE, SendMessageW,
            WM_ENDSESSION, WM_QUERYENDSESSION,
        },
    };

    /// A window nobody sees, which is never shown or activated.
    fn message_window() -> HWND {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let title: Vec<u16> = "orin\0".encode_utf16().collect();
        // SAFETY: a class every process has, and strings that outlive the call.
        unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        }
    }

    #[test]
    fn regression_a_session_end_waits_for_the_window_and_is_passed_on() {
        let hwnd = message_window();
        assert!(!hwnd.is_null(), "a message window");
        let (may_end, ended) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(0)));
        let (asked, told) = (may_end.clone(), ended.clone());
        let answers = Answers {
            may_end: Box::new(move || asked.get()),
            end: Box::new(move || told.set(told.get() + 1)),
        };
        watch(hwnd, answers).expect("the window is watched");
        // SAFETY: a window of this thread.
        let send = |message, wparam| unsafe { SendMessageW(hwnd, message, wparam, 0) };
        assert_eq!(send(WM_QUERYENDSESSION, 0), 0, "unsaved edits hold it back");
        assert_eq!(send(WM_ENDSESSION, 0), 0);
        assert_eq!(ended.get(), 0, "it was held back after all");
        may_end.set(true);
        assert_eq!(send(WM_QUERYENDSESSION, 0), 1);
        assert_eq!(send(WM_ENDSESSION, 1), 0);
        assert_eq!(ended.get(), 1, "stopped and saved before the answer");
        // SAFETY: a window of this thread.
        let length = unsafe { GetWindowTextLengthW(hwnd) };
        assert_eq!(length, 4, "its own procedure still answers the rest");
        // SAFETY: a window of this thread.
        assert_ne!(unsafe { DestroyWindow(hwnd) }, 0);
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/15 21:28:18.343453
+ Revised: 	2026/12/25 02:16:09.258122
*/

//! Keeps the window of a `--test-driver` run off the user's screen.
//!
//! The rendered tests start the real application while the user keeps working, so its window is
//! cloaked by DWM: it is still composed and painted, so `PrintWindow` captures and posted messages
//! work as before, but it never shows on the screen, in the taskbar or in Alt+Tab, and never takes
//! the foreground. Set [`SHOW_WINDOW_ENV`] to `1` to watch a run.

/// Set to `1` to see the application's window while the rendered tests drive it.
pub const SHOW_WINDOW_ENV: &str = "ORIN_SHOW_TEST_WINDOW";

/// Who drives this run: the UI test driver (`--test-driver`), or a person at the machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runner {
    TestDriver,
    Person,
}

/// `--test-driver` on the command line reads as the test driver running the window.
impl From<bool> for Runner {
    fn from(test_driver: bool) -> Self {
        if test_driver {
            Self::TestDriver
        } else {
            Self::Person
        }
    }
}

/// Whether a test-driver run keeps its window hidden (see [`SHOW_WINDOW_ENV`]).
pub fn hidden(runner: Runner, show: Option<&std::ffi::OsStr>) -> bool {
    runner == Runner::TestDriver && show.is_none_or(|value| value != "1")
}

/// Whether this run keeps its window hidden, going by its environment.
pub fn is_hidden(runner: Runner) -> bool {
    hidden(runner, std::env::var_os(SHOW_WINDOW_ENV).as_deref())
}

/// Cloaks every top-level window this thread creates from now on, when the run asks for it.
pub fn hide_if_asked(runner: Runner) {
    if !is_hidden(runner) {
        return;
    }
    if let Err(error) = platform::hide_windows_of_this_thread() {
        tracing::error!(target:"orin::desktop", %error, "Test window could not be hidden");
    }
}

#[cfg(windows)]
mod platform {
    use windows_sys::Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute},
        System::Threading::GetCurrentThreadId,
        UI::WindowsAndMessaging::{
            CWPSTRUCT, CallNextHookEx, GWL_EXSTYLE, GWL_STYLE, GetWindowLongPtrW, SWP_NOACTIVATE,
            SetWindowLongPtrW, SetWindowsHookExW, WH_CALLWNDPROC, WINDOWPOS, WM_CREATE,
            WM_SHOWWINDOW, WM_WINDOWPOSCHANGING, WS_CHILD, WS_EX_NOACTIVATE,
        },
    };

    /// Cloaks each top-level window of this thread as it is shown, before its first frame
    /// reaches the screen, and keeps it from ever becoming the active
    /// window, so the keyboard stays with whoever is at the machine. The hook stays for the life
    /// of the process.
    pub fn hide_windows_of_this_thread() -> Result<(), String> {
        // SAFETY: a hook procedure in this module, for this thread only.
        let hook = unsafe {
            SetWindowsHookExW(
                WH_CALLWNDPROC,
                Some(watch),
                std::ptr::null_mut(),
                GetCurrentThreadId(),
            )
        };
        if hook.is_null() {
            return Err(format!(
                "SetWindowsHookEx failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(())
    }

    unsafe extern "system" fn watch(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        // A non-negative code carries a message about to reach a window procedure.
        if code >= 0 {
            // SAFETY: for WH_CALLWNDPROC, `lparam` points to the CWPSTRUCT of the message.
            let message = unsafe { &*(lparam as *const CWPSTRUCT) };
            // SAFETY: a window handle Windows is delivering a message to.
            let style = unsafe { GetWindowLongPtrW(message.hwnd, GWL_STYLE) } as u32;
            if style & WS_CHILD == 0 {
                hide(message);
            }
        }
        // SAFETY: passes the message on, as every hook must.
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
    }

    /// What a top-level window of a hidden run gets for `message`: cloaked as it is shown (DWM
    /// refuses a window still in `WM_CREATE` with `E_HANDLE`, and nothing reaches the screen
    /// before it is shown), never activated by being created, shown or moved.
    fn hide(message: &CWPSTRUCT) {
        let showing = message.message == WM_SHOWWINDOW && message.wParam != 0;
        if message.message == WM_CREATE {
            never_activate(message.hwnd);
        }
        if showing && let Err(error) = cloak(message.hwnd) {
            tracing::error!(target:"orin::desktop", %error, "Test window could not be cloaked");
        }
        if message.message == WM_WINDOWPOSCHANGING {
            // SAFETY: for WM_WINDOWPOSCHANGING, `lParam` points to the WINDOWPOS the window
            // procedure receives next; flags set here are the ones Windows applies.
            let position = unsafe { &mut *(message.lParam as *mut WINDOWPOS) };
            position.flags |= SWP_NOACTIVATE;
        }
    }

    /// Showing the window (GPUI does it with `SetWindowPlacement`) or clicking it must not make
    /// it the foreground window.
    fn never_activate(hwnd: HWND) {
        // SAFETY: a window handle of this thread; only its extended style changes.
        unsafe {
            let extended = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, extended | WS_EX_NOACTIVATE as isize);
        }
    }

    fn cloak(hwnd: HWND) -> Result<(), String> {
        let on: i32 = 1;
        // SAFETY: a window handle of this thread and a BOOL of the size given.
        let result = unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_CLOAK as u32,
                (&raw const on).cast(),
                size_of::<i32>() as u32,
            )
        };
        if result < 0 {
            return Err(format!(
                "DwmSetWindowAttribute(DWMWA_CLOAK) failed: {result:#x}"
            ));
        }
        Ok(())
    }
}

/// The window opens beside the screen (`window_opening.rs`), at the size asked for: AppKit would make it
/// fit the screen, which on a build machine is smaller than the tests' window. It answers as a window in
/// use would, although nobody sees it and the keyboard stays with whoever is at the machine.
#[cfg(target_os = "macos")]
mod platform {
    use cocoa::{base::id, foundation::NSRect};
    use objc::{
        class, msg_send,
        runtime::{BOOL, Class, Imp, NO, Object, Sel, YES, class_addMethod},
        sel, sel_impl,
    };
    use std::ffi::CStr;

    /// `NSRect (id, SEL, NSRect, id)`, as the Objective-C runtime writes it.
    const FRAME_TYPES: &CStr =
        c"{CGRect={CGPoint=dd}{CGSize=dd}}@:{CGRect={CGPoint=dd}{CGSize=dd}}@";
    /// `NSUInteger (id, SEL)`.
    const STATE_TYPES: &CStr = c"Q@:";
    /// `NSScreen *(id, SEL)`.
    const SCREEN_TYPES: &CStr = c"@@:";
    /// `BOOL (id, SEL)`.
    const KEY_TYPES: &CStr = c"B@:";
    /// AppKit's `NSWindowOcclusionStateVisible`.
    const VISIBLE: u64 = 1 << 1;

    /// A window keeps the frame it was given, however tall the screen is.
    extern "C" fn as_asked(_: &Object, _: Sel, frame: NSRect, _: id) -> NSRect {
        frame
    }

    /// GPUI stops drawing a window that says it is covered, which one beside the screen may be.
    extern "C" fn visible(_: &Object, _: Sel) -> u64 {
        VISIBLE
    }

    /// A window beside the screen may be on none, and GPUI then draws it at 200% whatever it began at.
    extern "C" fn main_screen(_: &Object, _: Sel) -> id {
        // SAFETY: a class method of AppKit's, on the main thread, where windows are asked.
        unsafe { msg_send![class!(NSScreen), mainScreen] }
    }

    /// GPUI only tells a field that it lost the keyboard in the window that has it.
    extern "C" fn has_keyboard(_: &Object, _: Sel) -> BOOL {
        YES
    }

    pub fn hide_windows_of_this_thread() -> Result<(), String> {
        let frame: extern "C" fn(&Object, Sel, NSRect, id) -> NSRect = as_asked;
        let state: extern "C" fn(&Object, Sel) -> u64 = visible;
        let screen: extern "C" fn(&Object, Sel) -> id = main_screen;
        let key: extern "C" fn(&Object, Sel) -> BOOL = has_keyboard;
        // SAFETY: each function has the signature of the method it stands in for.
        let (frame, state, screen, key) = unsafe {
            (
                std::mem::transmute::<extern "C" fn(&Object, Sel, NSRect, id) -> NSRect, Imp>(
                    frame,
                ),
                std::mem::transmute::<extern "C" fn(&Object, Sel) -> u64, Imp>(state),
                std::mem::transmute::<extern "C" fn(&Object, Sel) -> id, Imp>(screen),
                std::mem::transmute::<extern "C" fn(&Object, Sel) -> BOOL, Imp>(key),
            )
        };
        replace(sel!(constrainFrameRect:toScreen:), frame, FRAME_TYPES)?;
        replace(sel!(occlusionState), state, STATE_TYPES)?;
        replace(sel!(screen), screen, SCREEN_TYPES)?;
        replace(sel!(isKeyWindow), key, KEY_TYPES)
    }

    /// Have GPUI's windows answer `method`, which they have from `NSWindow`, with `answer`.
    fn replace(method: Sel, answer: Imp, types: &CStr) -> Result<(), String> {
        let class = Class::get("GPUIWindow").ok_or("GPUI has no window class")?;
        // SAFETY: a registered class, a function of the method's own signature, before any window.
        let added = unsafe {
            class_addMethod(
                (class as *const Class).cast_mut(),
                method,
                answer,
                types.as_ptr(),
            )
        };
        if added == NO {
            return Err(format!("GPUI's window has its own {method:?}"));
        }
        Ok(())
    }
}

#[cfg(target_os = "linux")]
mod platform {
    /// Nothing to hide: the tests run on a virtual display.
    pub fn hide_windows_of_this_thread() -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Runner, hidden};
    use std::ffi::OsStr;

    #[test]
    fn unit_only_a_test_driver_run_hides_its_window_unless_asked_to_show_it() {
        assert!(hidden(Runner::TestDriver, None));
        assert!(hidden(Runner::TestDriver, Some(OsStr::new("0"))));
        assert!(!hidden(Runner::TestDriver, Some(OsStr::new("1"))));
        assert!(!hidden(Runner::Person, None));
    }
}

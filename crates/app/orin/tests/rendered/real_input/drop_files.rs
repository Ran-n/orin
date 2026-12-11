/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 03:59:33.970455
+ Revised: 	2026/12/11 08:11:31.804258
*/

//! A file dragged and dropped with the real mouse, through Windows' own drag and drop, as File
//! Explorer does it: the press lands on a window of the dragging thread, which then runs the
//! shell's drag loop with the file's data object, and the loop follows the real cursor and button
//! to the drop. A drag loop on a thread that never got the press doesn't see the release and
//! never ends, so the press goes to a small window of its own.

use super::{
    RealInput, STEP,
    gestures::{mouse, press, release},
};
use anyhow::{Context, Result, anyhow, bail};
use std::{path::Path, sync::mpsc, thread, time::Duration};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        System::{
            Com::IDataObject,
            LibraryLoader::GetModuleHandleW,
            Ole::{DROPEFFECT_COPY, OleInitialize, OleUninitialize},
        },
        UI::{
            Input::KeyboardAndMouse::{MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, VK_ESCAPE},
            Shell::{BHID_DataObject, IShellItem, SHCreateItemFromParsingName, SHDoDragDrop},
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, MSG, PM_REMOVE,
                PeekMessageW, RegisterClassW, WM_LBUTTONDOWN, WNDCLASSW, WS_EX_TOOLWINDOW,
                WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
            },
        },
    },
    core::{HSTRING, w},
};

const DROP_STEPS: i32 = 16;
/// The side of the window the press lands on, centred on the press.
const GRIP: i32 = 40;
/// How long the press, and the drag loop's end after the release, may take.
const LIMIT: Duration = Duration::from_secs(10);

/// What the dragging thread tells the test, in order.
enum Drag {
    /// The data object and the window are ready, or why not.
    Ready(Result<(), String>),
    /// The press reached the window: the drag loop starts.
    Pressed,
    /// The drag loop ended.
    Ended(Result<(), String>),
}

impl RealInput {
    /// Press at `from`, drag `file` to `to` in steps and release there.
    pub fn drop_file(&self, file: &Path, (from, to): ((i32, i32), (i32, i32))) -> Result<()> {
        let (tell, told) = mpsc::channel();
        let file = file.to_owned();
        // The drag loop runs on a thread of its own, as OLE wants, while this one moves the mouse.
        thread::spawn(move || drag_thread(&file, from, &tell));
        match told.recv().context("the drag thread")? {
            Drag::Ready(ready) => ready.map_err(|error| anyhow!("the drag's start: {error}"))?,
            _ => bail!("the drag thread answered out of order"),
        }
        self.move_to(from)?;
        mouse(MOUSEEVENTF_LEFTDOWN, 0)?;
        if !matches!(told.recv_timeout(LIMIT), Ok(Drag::Pressed)) {
            mouse(MOUSEEVENTF_LEFTUP, 0)?;
            bail!("the press didn't reach the dragging window");
        }
        thread::sleep(STEP * 4);
        for step in 1..=DROP_STEPS {
            let x = from.0 + (to.0 - from.0) * step / DROP_STEPS;
            let y = from.1 + (to.1 - from.1) * step / DROP_STEPS;
            self.move_to((x, y))?;
        }
        thread::sleep(STEP * 4);
        mouse(MOUSEEVENTF_LEFTUP, 0)?;
        ended(&told)
    }
}

/// The drag loop's result; one still running after `LIMIT` is cancelled with Escape and fails.
fn ended(told: &mpsc::Receiver<Drag>) -> Result<()> {
    if let Ok(Drag::Ended(result)) = told.recv_timeout(LIMIT) {
        return result.map_err(|error| anyhow!("the drag: {error}"));
    }
    press(VK_ESCAPE)?;
    release(VK_ESCAPE)?;
    let cancelled = told.recv_timeout(LIMIT).is_ok();
    bail!("the drag loop didn't end after the release (cancelled with Escape: {cancelled})")
}

/// Make `file`'s data object and the window at `from`, wait for the press on it, run the drag.
fn drag_thread(file: &Path, from: (i32, i32), tell: &mpsc::Sender<Drag>) {
    if let Err(error) = unsafe { OleInitialize(None) } {
        let _ = tell.send(Drag::Ready(Err(error.to_string())));
        return;
    }
    let started = data_object(file).and_then(|data| Ok((data, grip_window(from)?)));
    let _ = tell.send(Drag::Ready(
        started.as_ref().map(|_| ()).map_err(Clone::clone),
    ));
    if let Ok((data, window)) = started {
        if wait_for_press(window) {
            let _ = tell.send(Drag::Pressed);
            let dragged = unsafe { SHDoDragDrop(Some(window), &data, None, DROPEFFECT_COPY) };
            let _ = tell.send(Drag::Ended(dragged.map(|_| ()).map_err(|e| e.to_string())));
        }
        let _ = unsafe { DestroyWindow(window) };
    }
    unsafe { OleUninitialize() };
}

/// The data object File Explorer hands over for `file`. The shell refuses a path with `..` in
/// it as an invalid parameter, so the path is resolved first.
fn data_object(file: &Path) -> Result<IDataObject, String> {
    let file = std::path::absolute(file).map_err(|error| error.to_string())?;
    let path = HSTRING::from(file.as_path());
    let item: IShellItem =
        unsafe { SHCreateItemFromParsingName(&path, None) }.map_err(|error| error.to_string())?;
    unsafe { item.BindToHandler(None, &BHID_DataObject) }.map_err(|error| error.to_string())
}

/// A small window on top of everything, centred on `at`, for the press to land on.
fn grip_window((x, y): (i32, i32)) -> Result<HWND, String> {
    let instance = unsafe { GetModuleHandleW(None) }.map_err(|error| error.to_string())?;
    let class = WNDCLASSW {
        lpfnWndProc: Some(grip_procedure),
        hInstance: instance.into(),
        lpszClassName: w!("OrinTestDragSource"),
        ..Default::default()
    };
    // A second drag in the same run finds the class already there, which is fine.
    unsafe { RegisterClassW(&class) };
    unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            w!("OrinTestDragSource"),
            w!(""),
            WS_POPUP | WS_VISIBLE,
            x - GRIP / 2,
            y - GRIP / 2,
            GRIP,
            GRIP,
            None,
            None,
            Some(instance.into()),
            None,
        )
    }
    .map_err(|error| error.to_string())
}

extern "system" fn grip_procedure(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(window, message, w, l) }
}

/// Pump this thread's messages until the left button goes down on `window`, for up to `LIMIT`.
fn wait_for_press(window: HWND) -> bool {
    let deadline = std::time::Instant::now() + LIMIT;
    let mut message = MSG::default();
    while std::time::Instant::now() < deadline {
        while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
            if message.message == WM_LBUTTONDOWN && message.hwnd == window {
                return true;
            }
            unsafe { DispatchMessageW(&message) };
        }
        thread::sleep(Duration::from_millis(5));
    }
    false
}

#[test]
fn unit_a_dragged_file_s_path_may_climb_out_of_its_folder() {
    // The avatar test drags `<fixture>/../dropped.png`, which the shell refused as it was.
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("fixture")).unwrap();
    std::fs::write(folder.path().join("dropped.png"), b"png").unwrap();
    let file = folder.path().join("fixture").join("..").join("dropped.png");
    let made = thread::spawn(move || {
        unsafe { OleInitialize(None) }.unwrap();
        let made = data_object(&file).map(|_| ());
        unsafe { OleUninitialize() };
        made
    });
    assert_eq!(made.join().unwrap(), Ok(()));
}

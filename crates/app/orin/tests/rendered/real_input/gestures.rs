// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:43.713711
//+ Revised: 	2026/11/24 13:11:26.960774
// -----------------------------------------------------------------------------

//! Gestures with the real mouse and keyboard, sent with `SendInput`.

use super::{RealInput, STEP};
use anyhow::{Context, Result, ensure};
use std::thread;
use windows::Win32::{
    Foundation::POINT,
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS,
            KEYBDINPUT, KEYEVENTF_KEYUP, MOUSE_EVENT_FLAGS, MOUSEEVENTF_LEFTDOWN,
            MOUSEEVENTF_LEFTUP, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL,
            MOUSEINPUT, SendInput, VIRTUAL_KEY,
        },
        WindowsAndMessaging::{GetCursorPos, SetCursorPos},
    },
};

const DRAG_STEPS: i32 = 12;
/// One notch of the wheel, as Windows counts it.
const NOTCH: i32 = 120;

impl RealInput {
    /// Move the cursor to the screen point `(x, y)`.
    pub fn move_to(&self, (x, y): (i32, i32)) -> Result<()> {
        unsafe { SetCursorPos(x, y) }.context("move the cursor")?;
        thread::sleep(STEP);
        let mut now = POINT::default();
        unsafe { GetCursorPos(&mut now) }.context("where the cursor is")?;
        ensure!(
            (now.x, now.y) == (x, y),
            "someone else moved the mouse: it is at {now:?}, not ({x}, {y})"
        );
        Ok(())
    }

    pub fn click(&self, at: (i32, i32)) -> Result<()> {
        self.move_to(at)?;
        mouse(MOUSEEVENTF_LEFTDOWN, 0)?;
        thread::sleep(STEP);
        mouse(MOUSEEVENTF_LEFTUP, 0)?;
        thread::sleep(STEP * 4);
        Ok(())
    }

    /// Press and release the right button at `at`, as a context-menu click does.
    pub fn right_click(&self, at: (i32, i32)) -> Result<()> {
        self.move_to(at)?;
        mouse(MOUSEEVENTF_RIGHTDOWN, 0)?;
        thread::sleep(STEP);
        mouse(MOUSEEVENTF_RIGHTUP, 0)?;
        thread::sleep(STEP * 4);
        Ok(())
    }

    /// Press at `from`, move by `(dx, dy)` in steps, and release.
    pub fn drag(&self, from: (i32, i32), (dx, dy): (i32, i32)) -> Result<()> {
        self.move_to(from)?;
        mouse(MOUSEEVENTF_LEFTDOWN, 0)?;
        thread::sleep(STEP * 2);
        for step in 1..=DRAG_STEPS {
            let x = from.0 + dx * step / DRAG_STEPS;
            let y = from.1 + dy * step / DRAG_STEPS;
            self.move_to((x, y))?;
        }
        mouse(MOUSEEVENTF_LEFTUP, 0)?;
        thread::sleep(STEP * 8);
        Ok(())
    }

    /// Turn the wheel over the screen point `at`; negative scrolls down.
    pub fn wheel(&self, at: (i32, i32), notches: i32) -> Result<()> {
        self.move_to(at)?;
        for _ in 0..notches.abs() {
            mouse(MOUSEEVENTF_WHEEL, NOTCH * notches.signum())?;
            thread::sleep(STEP);
        }
        Ok(())
    }

    /// Press `key` with `held` down.
    pub fn keys(&self, held: &[VIRTUAL_KEY], key: VIRTUAL_KEY) -> Result<()> {
        for held in held {
            press(*held)?;
        }
        press(key)?;
        release(key)?;
        for held in held.iter().rev() {
            release(*held)?;
        }
        thread::sleep(STEP * 5);
        Ok(())
    }
}

pub(super) fn held(key: VIRTUAL_KEY) -> bool {
    // The sign bit says it is down now.
    unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
}

pub(super) fn press(key: VIRTUAL_KEY) -> Result<()> {
    send(keyboard(key, Default::default()))
}

pub(super) fn release(key: VIRTUAL_KEY) -> Result<()> {
    send(keyboard(key, KEYEVENTF_KEYUP))
}

fn keyboard(key: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    let ki = KEYBDINPUT {
        wVk: key,
        dwFlags: flags,
        ..Default::default()
    };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki },
    }
}

pub(super) fn mouse(flags: MOUSE_EVENT_FLAGS, data: i32) -> Result<()> {
    let mi = MOUSEINPUT {
        dwFlags: flags,
        mouseData: data as u32,
        ..Default::default()
    };
    send(INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 { mi },
    })
}

fn send(input: INPUT) -> Result<()> {
    let sent = unsafe { SendInput(&[input], size_of::<INPUT>() as i32) };
    ensure!(sent == 1, "Windows refused the input");
    Ok(())
}

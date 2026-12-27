/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 11:58:46.473304
+ Revised: 	2026/12/27 07:12:35.809925
*/

//! A window whose keys go through the driver. What only the system knows (finding, measuring,
//! capturing and pointing at it) is `native`: X11 on Linux, the window server on macOS.

use super::native::{self, Native};
use crate::rendered::driver::Pipe;
#[cfg(target_os = "linux")]
use anyhow::ensure;
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::{
    cell::Cell,
    fs,
    rc::Rc,
    thread,
    time::{Duration, Instant},
};

/// A computer with a busy disk takes longer than it does to draw.
const APPEAR_LIMIT: Duration = Duration::from_secs(60);
/// How many turns of the wheel are sent before the window is waited for.
const NOTCHES_AT_ONCE: i32 = 250;
/// How long the window gets to handle what the pointer did.
#[cfg(target_os = "linux")]
const HANDLED_LIMIT: Duration = Duration::from_secs(30);
/// Longer than GPUI's time between the presses of a double click (400 ms), and how near they are.
const DOUBLE_CLICK: Duration = Duration::from_millis(500);
const NEAR: f64 = 5.0;

#[derive(Clone, Copy, Debug)]
pub enum Button {
    Left,
    Right,
}

/// What the pointer does.
#[derive(Clone, Copy, Debug)]
pub enum Pointer {
    Move,
    /// Move with the left button held.
    Drag,
    Down(Button),
    Up(Button),
    /// Turns of the wheel; negative scrolls down.
    Wheel(i32),
}

/// What each thread of `process` waits for, as Linux tells it; elsewhere nothing.
fn what_it_does(process: u32) -> String {
    let threads = fs::read_dir(format!("/proc/{process}/task"));
    let threads = threads.into_iter().flatten().flatten().map(|thread| {
        let read = |name| fs::read_to_string(thread.path().join(name)).unwrap_or_default();
        let state = read("status");
        let state = state.lines().find(|line| line.starts_with("State:"));
        let (name, waits) = (read("comm"), read("wchan"));
        format!("{}: {} {waits}", name.trim(), state.unwrap_or_default())
    });
    threads.collect::<Vec<_>>().join("\n")
}

pub struct AppWindow {
    pub(in crate::rendered) native: Native,
    /// None for an Orin started by another, which has no driver.
    pipe: Option<Rc<Pipe>>,
    /// The folder of the chat it shows; none for the main window.
    chat: Option<String>,
    /// When and where a button was last pressed.
    pressed: Cell<Option<(Instant, (f64, f64))>>,
    /// Set for a live session on the tester's own agent account, whose text can name them: no
    /// capture is taken, so none of it can reach a baseline or the README.
    pub(crate) live: Cell<bool>,
}

impl AppWindow {
    /// The first window of `process`, once it is shown.
    pub fn wait(process: u32) -> Result<Self> {
        Self::wait_for(process, None)
    }

    /// The window of `process` titled exactly `title`, once it is shown.
    #[cfg(feature = "agent-fixture")]
    pub fn wait_titled(process: u32, title: &str) -> Result<Self> {
        Self::wait_for(process, Some(title))
    }

    fn wait_for(process: u32, title: Option<&str>) -> Result<Self> {
        let deadline = Instant::now() + APPEAR_LIMIT;
        loop {
            if let Some(native) = native::find(process, title)? {
                return Ok(Self {
                    native,
                    pipe: None,
                    chat: None,
                    pressed: Cell::default(),
                    live: Cell::default(),
                });
            }
            if Instant::now() > deadline {
                let doing = what_it_does(process);
                bail!("Orin process {process} opened no window titled {title:?}\n{doing}");
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    /// Its input goes through `pipe`, to the chat in `chat` or else the main window.
    pub fn driven_by(mut self, pipe: Rc<Pipe>, chat: Option<String>) -> Self {
        self.pipe = Some(pipe);
        self.chat = chat;
        self
    }

    fn request(&self, mut command: Value) -> Result<()> {
        let pipe = self.pipe.as_ref().context("this window has no driver")?;
        command["window"] = json!(self.chat);
        pipe.request(command)?;
        Ok(())
    }

    /// Wait until the window server shows the window as it is now. A frame waits for one of the three
    /// images a window has, which come free as the server shows newer ones, so once this many more were
    /// drawn the server is past everything drawn before.
    #[cfg(target_os = "macos")]
    pub fn shown_as_it_is(&self) -> Result<()> {
        const FRAMES: u32 = 4;
        if self.pipe.is_none() {
            return Ok(());
        }
        (0..FRAMES).try_for_each(|_| self.request(json!({"command": "drawn"})))
    }

    /// Wait until it has drawn itself again.
    pub fn drawn_afresh(&self) -> Result<()> {
        match self.pipe {
            Some(_) => self.request(json!({"command": "drawn"})),
            None => Ok(()),
        }
    }

    /// Have it handle what the system told it, before it is asked about.
    pub fn wake(&self) -> Result<()> {
        self.native.wake()
    }

    /// Its size in the pixels a capture has.
    pub fn dimensions(&self) -> Result<(u32, u32)> {
        self.native.dimensions()
    }

    /// Move the pointer to the status bar's empty left corner, where nothing reacts to hover.
    pub fn park_pointer(&self) -> Result<()> {
        let (_, height) = self.dimensions()?;
        let y = f64::from(height) / self.native.scale()? - 3.0;
        self.pointer(Pointer::Move, (2.0, y))
    }

    fn pointer(&self, act: Pointer, at: (f64, f64)) -> Result<()> {
        self.native
            .pointer(act, at, |command| self.request(command))
    }

    /// Press at `from`, move in steps with the left button held, and release at `to`.
    pub fn drag(&self, from: (f64, f64), to: (f64, f64)) -> Result<()> {
        const STEPS: u32 = 8;
        self.pointer(Pointer::Move, from)?;
        self.pointer(Pointer::Down(Button::Left), from)?;
        for step in 1..=STEPS {
            let progress = f64::from(step) / f64::from(STEPS);
            let at = |from: f64, to: f64| from + (to - from) * progress;
            self.pointer(Pointer::Drag, (at(from.0, to.0), at(from.1, to.1)))?;
            // A frame in between, as a hand leaves: what is dragged is drawn where it is now.
            thread::sleep(Duration::from_millis(20));
        }
        self.pointer(Pointer::Up(Button::Left), to)?;
        self.handled(to)
    }

    pub fn click(&self, x: f64, y: f64) -> Result<()> {
        self.press_and_release((x, y), Button::Left)
    }

    pub fn right_click(&self, x: f64, y: f64) -> Result<()> {
        self.press_and_release((x, y), Button::Right)
    }

    fn press_and_release(&self, at: (f64, f64), button: Button) -> Result<()> {
        self.apart_from_the_last(at);
        self.pointer(Pointer::Move, at)?;
        self.pointer(Pointer::Down(button), at)?;
        match self.pointer(Pointer::Up(button), at) {
            // The press closed the window before the button was let go.
            Err(_) if self.dimensions().is_err() => Ok(()),
            done => done.and_then(|()| self.handled(at)),
        }
    }

    /// Wait until a press at `at` isn't the second of a double click, which some buttons ignore.
    fn apart_from_the_last(&self, at: (f64, f64)) {
        if let Some((pressed, last)) = self.pressed.replace(Some((Instant::now(), at))) {
            let near = (at.0 - last.0).abs() <= NEAR && (at.1 - last.1).abs() <= NEAR;
            let left = DOUBLE_CLICK.saturating_sub(pressed.elapsed());
            if near && !left.is_zero() {
                thread::sleep(left);
                self.pressed.set(Some((Instant::now(), at)));
            }
        }
    }

    /// macOS's events are answered once they were handled.
    #[cfg(not(target_os = "linux"))]
    fn handled(&self, _: (f64, f64)) -> Result<()> {
        Ok(())
    }

    /// Wait until the window has handled what the pointer did at `at`: it goes through the X server, and
    /// what is typed next, through the driver, could overtake it. The window has when it knows of a move
    /// made after it, to the next pixel.
    #[cfg(target_os = "linux")]
    fn handled(&self, (x, y): (f64, f64)) -> Result<()> {
        let Some(pipe) = &self.pipe else {
            return Ok(());
        };
        // A press may close the window it was in.
        let Ok((width, height)) = self.dimensions() else {
            return Ok(());
        };
        // A drag may end outside the window, even off the display, where the pointer can't go.
        let inside = |at: f64, end: u32| at.round().clamp(0.0, f64::from(end) - 2.0);
        let beside = (inside(x, width) + 1.0, inside(y, height));
        if self.pointer(Pointer::Move, beside).is_err() {
            return Ok(());
        }
        let deadline = Instant::now() + HANDLED_LIMIT;
        loop {
            self.wake()?;
            let asked = json!({"command": "pointer", "window": self.chat});
            let Ok(told) = pipe.request(asked) else {
                return Ok(());
            };
            let (told_x, told_y) = (told["x"].as_f64(), told["y"].as_f64());
            let there =
                |told: Option<f64>, at: f64| told.is_some_and(|told| (told - at).abs() < 0.5);
            if there(told_x, beside.0) && there(told_y, beside.1) {
                return Ok(());
            }
            ensure!(
                Instant::now() < deadline,
                "the window never knew of the pointer at {beside:?}: {told}"
            );
            thread::sleep(Duration::from_millis(10));
        }
    }

    /// Turn the wheel `notches` times at logical `(x, y)`; negative scrolls down. A long scroll goes in
    /// parts, each handled before the next: thousands of waiting notches would hold up every answer.
    pub fn wheel(&self, x: f64, y: f64, notches: i32) -> Result<()> {
        let mut left = notches;
        while left != 0 {
            let part = left.clamp(-NOTCHES_AT_ONCE, NOTCHES_AT_ONCE);
            left -= part;
            self.pointer(Pointer::Move, (x, y))?;
            self.pointer(Pointer::Wheel(part), (x, y))?;
            self.handled((x, y))?;
        }
        Ok(())
    }

    pub fn type_text(&self, text: &str) -> Result<()> {
        self.request(json!({"command": "type", "text": text}))
    }

    pub fn enter(&self) -> Result<()> {
        self.request(json!({"command": "key", "keys": "enter"}))
    }

    #[cfg(feature = "agent-fixture")]
    pub fn escape(&self) -> Result<()> {
        self.request(json!({"command": "key", "keys": "escape"}))
    }

    /// Give the window a new size; it has no border of the system's to count.
    #[cfg(feature = "agent-fixture")]
    pub fn resize_outer(&self, width: i32, height: i32) -> Result<()> {
        self.request(json!({"command": "resize", "width": width, "height": height}))?;
        thread::sleep(Duration::from_millis(300));
        Ok(())
    }

    /// Ask it to close, as its close button does; an Orin with no driver is asked to end.
    pub fn close(&self) {
        let asked = match self.pipe {
            Some(_) => self.request(json!({"command": "close"})),
            None => self.native.ask_to_end(),
        };
        if let Err(error) = asked {
            crate::rendered::note::note(&format!("a window could not be closed: {error:#}"));
        }
    }
}

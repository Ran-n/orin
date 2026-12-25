/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 11:58:47.056955
+ Revised: 	2026/12/24 16:59:16.582079
*/

//! The window as the X server knows it, on the virtual display the suite runs under
//! (`packaging/linux/rendered-tests.sh`): on any other the tests refuse to start, so nothing ever
//! shows on, or reads from, somebody's screen.

use super::driven::{Button, Pointer};
use anyhow::{Context, Result, bail, ensure};
use image::RgbImage;
use serde_json::Value;
use std::{env, process::Command, thread, time::Duration};
use x11rb::{
    connection::Connection,
    protocol::{
        xproto::{
            AtomEnum, BUTTON_PRESS_EVENT, BUTTON_RELEASE_EVENT, ClientMessageEvent,
            ConfigureWindowAux, ConnectionExt, EventMask, ImageFormat, InputFocus,
            MOTION_NOTIFY_EVENT, MapState, StackMode, Window,
        },
        xtest::ConnectionExt as _,
    },
    rust_connection::RustConnection,
};

/// Names the virtual display the suite was given; it has to be the one in `DISPLAY`.
const TEST_DISPLAY_ENV: &str = "ORIN_TEST_DISPLAY";
/// Longer than any title Orin gives a window, in 4-byte units.
const TITLE_UNITS: u32 = 1024;

/// X11's buttons for a turn of the wheel.
const WHEEL_UP: u8 = 4;
const WHEEL_DOWN: u8 = 5;
/// How long the app gets to read a pointer event before the next.
const TAKEN: Duration = Duration::from_millis(10);

fn number(button: Button) -> u8 {
    match button {
        Button::Left => 1,
        Button::Right => 3,
    }
}

pub struct Native {
    connection: RustConnection,
    window: Window,
    process: u32,
}

/// The shown window of `process`, titled `title` when one is given.
pub fn find(process: u32, title: Option<&str>) -> Result<Option<Native>> {
    let connection = connect()?;
    let root = connection.setup().roots[0].root;
    // No window manager runs there, so every window is the root's own.
    let windows = connection.query_tree(root)?.reply()?.children;
    for window in windows {
        // One may close while the others are asked about.
        if of_process(&connection, window, process, title).unwrap_or(false) {
            return Ok(Some(Native {
                connection,
                window,
                process,
            }));
        }
    }
    Ok(None)
}

fn connect() -> Result<RustConnection> {
    let display = env::var("DISPLAY").unwrap_or_default();
    ensure!(
        !display.is_empty() && env::var(TEST_DISPLAY_ENV).is_ok_and(|test| test == display),
        "the rendered tests run on a virtual display only: bash packaging/linux/rendered-tests.sh"
    );
    let (connection, _) = x11rb::connect(None).context("connect to the virtual display")?;
    Ok(connection)
}

fn of_process(
    connection: &RustConnection,
    window: Window,
    process: u32,
    title: Option<&str>,
) -> Result<bool> {
    let shown = connection.get_window_attributes(window)?.reply()?.map_state == MapState::VIEWABLE;
    let owner = property(connection, window, "_NET_WM_PID", AtomEnum::CARDINAL.into())?;
    if !shown || owner != process.to_ne_bytes() {
        return Ok(false);
    }
    let Some(title) = title else {
        return Ok(true);
    };
    // A window opens with the plain name alone; the other comes when its title is next set.
    let text = atom(connection, "UTF8_STRING")?;
    let named = property(connection, window, "_NET_WM_NAME", text)?;
    let plain = property(connection, window, "WM_NAME", AtomEnum::STRING.into())?;
    Ok(named == title.as_bytes() || plain == title.as_bytes())
}

fn property(connection: &RustConnection, window: Window, name: &str, kind: u32) -> Result<Vec<u8>> {
    let name = atom(connection, name)?;
    let read = connection.get_property(false, window, name, kind, 0, TITLE_UNITS)?;
    Ok(read.reply()?.value)
}

fn atom(connection: &RustConnection, name: &str) -> Result<u32> {
    Ok(connection
        .intern_atom(false, name.as_bytes())?
        .reply()?
        .atom)
}

impl Native {
    pub fn dimensions(&self) -> Result<(u32, u32)> {
        let geometry = self.connection.get_geometry(self.window)?.reply()?;
        Ok((geometry.width.into(), geometry.height.into()))
    }

    /// Send the window a message that means nothing. While GPUI waits for the X server's answer to a
    /// request, it takes in the events that came before it (the window's new size, a press), and
    /// looks at them only once another arrives.
    pub fn wake(&self) -> Result<()> {
        let kind = atom(&self.connection, "_ORIN_TEST_WAKE")?;
        let message = ClientMessageEvent::new(32, self.window, kind, [0u32; 5]);
        self.connection
            .send_event(false, self.window, EventMask::NO_EVENT, message)?;
        self.connection.flush()?;
        Ok(())
    }

    /// Pixels to a logical one: the virtual display is at 100%.
    pub fn scale(&self) -> Result<f64> {
        Ok(1.0)
    }

    pub fn pixels(&self) -> Result<RgbImage> {
        let (width, height) = self.dimensions()?;
        let (format, all) = (ImageFormat::Z_PIXMAP, u32::MAX);
        let (across, down) = (u16::try_from(width)?, u16::try_from(height)?);
        let image = self
            .connection
            .get_image(format, self.window, 0, 0, across, down, all)?
            .reply()
            .context("read the window's pixels")?;
        ensure!(
            image.data.len() == width as usize * height as usize * 4,
            "the virtual display needs 24-bit colour in 32-bit pixels, not depth {}",
            image.depth
        );
        let rgb = image.data.chunks_exact(4);
        let rgb = rgb
            .flat_map(|pixel| [pixel[2], pixel[1], pixel[0]])
            .collect();
        RgbImage::from_raw(width, height, rgb).context("a whole image")
    }

    /// Move or press the virtual display's own pointer over the window, raised above the others: no
    /// window manager is there to do it.
    pub fn pointer(
        &self,
        act: Pointer,
        (x, y): (f64, f64),
        _: impl FnOnce(Value) -> Result<()>,
    ) -> Result<()> {
        let raised = ConfigureWindowAux::new().stack_mode(StackMode::ABOVE);
        self.connection.configure_window(self.window, &raised)?;
        let root = self.connection.setup().roots[0].root;
        let (x, y) = (x.round() as i16, y.round() as i16);
        let to = self
            .connection
            .translate_coordinates(self.window, root, x, y)?;
        let to = to.reply()?;
        let press = |kind: u8, detail: u8| -> Result<()> {
            let (connection, now) = (&self.connection, x11rb::CURRENT_TIME);
            connection.xtest_fake_input(kind, detail, now, root, to.dst_x, to.dst_y, 0)?;
            Ok(())
        };
        match act {
            Pointer::Move | Pointer::Drag => press(MOTION_NOTIFY_EVENT, 0)?,
            Pointer::Down(button) => {
                // A press makes a window the active one; with no window manager, nothing else does.
                let (window, now) = (self.window, x11rb::CURRENT_TIME);
                self.connection
                    .set_input_focus(InputFocus::PARENT, window, now)?;
                press(BUTTON_PRESS_EVENT, number(button))?;
            }
            Pointer::Up(button) => press(BUTTON_RELEASE_EVENT, number(button))?,
            Pointer::Wheel(notches) => {
                let wheel = if notches > 0 { WHEEL_UP } else { WHEEL_DOWN };
                for _ in 0..notches.unsigned_abs() {
                    press(BUTTON_PRESS_EVENT, wheel)?;
                    press(BUTTON_RELEASE_EVENT, wheel)?;
                }
            }
        }
        // Answered once the server has handled it all; the app then has it queued.
        self.connection.get_input_focus()?.reply()?;
        thread::sleep(TAKEN);
        Ok(())
    }

    /// Ask its process to end, as a session's end does.
    pub fn ask_to_end(&self) -> Result<()> {
        let id = self.process.to_string();
        let sent = Command::new("kill").args(["-TERM", &id]).status()?;
        if !sent.success() {
            bail!("process {id} could not be asked to end");
        }
        Ok(())
    }
}

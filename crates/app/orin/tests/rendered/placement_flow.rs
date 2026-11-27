// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 13:11:27.122830
//+ Revised: 	2026/11/26 15:30:42.696375
// -----------------------------------------------------------------------------

//! The window opens on the monitor it was left on, whatever the primary monitor's scale.

use super::{
    driver::AppDriver,
    monitor,
    state::{NARROW, Viewport},
};
use anyhow::{Result, ensure};
use windows::Win32::Foundation::RECT;

/// GPUI rounds a place to logical pixels and back.
const CLOSE: i32 = 3;

fn close(a: RECT, b: RECT) -> bool {
    let pairs = [
        (a.left, b.left),
        (a.top, b.top),
        (a.right, b.right),
        (a.bottom, b.bottom),
    ];
    pairs.iter().all(|(a, b)| (a - b).abs() <= CLOSE)
}

pub fn the_window_opens_on_the_monitor_it_was_left_on() -> Result<()> {
    const SIZE: Viewport = NARROW;
    let mut app = AppDriver::start()?;
    app.resize(SIZE.0, SIZE.1)?;
    let Some(area) = monitor::another_unscaled(&app.window)? else {
        crate::rendered::note::note("SKIPPED: it needs a second monitor at 100%");
        return app.shutdown();
    };
    monitor::move_into(&app.window, area)?;
    let left = app.window.outside()?;

    let mut app = app.restart()?;

    let mut again = app.window.outside()?;
    for _ in 0..50 {
        if close(again, left) {
            return app.shutdown();
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        again = app.window.outside()?;
    }
    ensure!(
        close(again, left),
        "left at {left:?}, it opened at {again:?}"
    );
    app.shutdown()
}

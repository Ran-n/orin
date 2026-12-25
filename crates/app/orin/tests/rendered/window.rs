/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 11:58:46.269713
+ Revised: 	2026/12/24 13:44:45.789578
*/

//! The app's native window, one adapter per system: finding it, giving it the mouse and keyboard, and
//! what it measures. The real pointer and keyboard are never used.
//!
//! On Windows the input is native messages posted to the window, which stays cloaked. Elsewhere the
//! keys go through the driver into GPUI (`crates/ui/workspace/src/driver/input.rs`), and the pointer is
//! the virtual display's on Linux and the app's own events on macOS. Capturing the window is `capture.rs`.

#[cfg(windows)]
pub mod monitor;
#[cfg(windows)]
mod wheel;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{AppWindow, count_in_pixels};

#[cfg(not(windows))]
mod driven;
#[cfg(target_os = "macos")]
#[path = "window/macos.rs"]
pub(super) mod native;
#[cfg(target_os = "linux")]
#[path = "window/x11.rs"]
pub(super) mod native;
#[cfg(not(windows))]
pub use driven::AppWindow;

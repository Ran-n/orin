// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 14:19:29.497092
//+ Revised: 	2026/11/18 13:04:59.279303
// -----------------------------------------------------------------------------

//! Whether the person asked their system for less motion, so pulsing and other movement can stop.
//!
//! On Windows this is "Show animations in Windows" (Settings › Accessibility › Visual effects).
//! GPUI 0.2.2 has no such query, and on Linux and macOS Orin doesn't read one yet, so motion stays
//! on there.

#[cfg(windows)]
use windows_sys::Win32::{
    Foundation::FALSE,
    UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW},
};

/// True when the system asks apps not to animate.
#[cfg(windows)]
pub fn reduce_motion() -> bool {
    client_area_animations() == Some(false)
}

/// Whether Windows animates client areas, or `None` when the setting can't be read.
#[cfg(windows)]
fn client_area_animations() -> Option<bool> {
    let mut animations = FALSE;
    // SAFETY: SPI_GETCLIENTAREAANIMATION writes one BOOL through the pointer, which points at
    // `animations` for the duration of the call.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&raw mut animations).cast(),
            0,
        )
    };
    if read == FALSE {
        tracing::debug!(target: "orin::desktop", "the animation setting could not be read; keeping motion");
        return None;
    }
    Some(animations != FALSE)
}

#[cfg(not(windows))]
pub fn reduce_motion() -> bool {
    false
}

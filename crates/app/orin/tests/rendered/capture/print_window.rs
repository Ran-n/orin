/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 11:58:45.416902
+ Revised: 	2026/12/24 13:44:43.230632
*/

//! A window's pixels through `PrintWindow`, which works while it is cloaked or covered.

use anyhow::{Result, ensure};
use image::RgbImage;
use std::mem::size_of;
use windows::Win32::{
    Foundation::HWND,
    Graphics::Gdi::*,
    Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow},
};

/// The client area of `window`, which measures `width` by `height`.
pub fn pixels(window: HWND, (width, height): (u32, u32)) -> Result<RgbImage> {
    CaptureSurface::new(window, width, height)?.pixels(width, height)
}

struct CaptureSurface {
    window: HWND,
    source: HDC,
    memory: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
}

impl CaptureSurface {
    fn new(window: HWND, width: u32, height: u32) -> Result<Self> {
        let mut surface = Self {
            window,
            source: HDC::default(),
            memory: HDC::default(),
            bitmap: HBITMAP::default(),
            previous: HGDIOBJ::default(),
        };
        surface.source = unsafe { GetDC(Some(window)) };
        ensure!(!surface.source.0.is_null(), "GetDC failed");
        surface.memory = unsafe { CreateCompatibleDC(Some(surface.source)) };
        ensure!(!surface.memory.0.is_null(), "CreateCompatibleDC failed");
        surface.bitmap =
            unsafe { CreateCompatibleBitmap(surface.source, width as i32, height as i32) };
        ensure!(!surface.bitmap.0.is_null(), "CreateCompatibleBitmap failed");
        surface.previous = unsafe { SelectObject(surface.memory, surface.bitmap.into()) };
        ensure!(!surface.previous.0.is_null(), "SelectObject failed");
        Ok(surface)
    }

    fn pixels(&self, width: u32, height: u32) -> Result<RgbImage> {
        ensure!(
            unsafe { PrintWindow(self.window, self.memory, PRINT_WINDOW_FLAGS(3)) }.as_bool(),
            "PrintWindow failed"
        );
        let mut information = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                biHeight: -(height as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = vec![0_u8; width as usize * height as usize * 4];
        unsafe { SelectObject(self.memory, self.previous) };
        let lines = unsafe {
            GetDIBits(
                self.source,
                self.bitmap,
                0,
                height,
                Some(pixels.as_mut_ptr().cast()),
                &mut information,
                DIB_RGB_COLORS,
            )
        };
        ensure!(
            lines == height as i32,
            "GetDIBits copied {lines}/{height} rows"
        );
        let rgb = pixels
            .chunks_exact(4)
            .flat_map(|pixel| [pixel[2], pixel[1], pixel[0]])
            .collect();
        Ok(RgbImage::from_raw(width, height, rgb).expect("validated pixel buffer length"))
    }
}

impl Drop for CaptureSurface {
    fn drop(&mut self) {
        unsafe {
            if !self.previous.0.is_null() {
                SelectObject(self.memory, self.previous);
            }
            if !self.bitmap.0.is_null() && !DeleteObject(self.bitmap.into()).as_bool() {
                crate::rendered::note::note("a capture's bitmap could not be freed");
            }
            if !self.memory.0.is_null() && !DeleteDC(self.memory).as_bool() {
                crate::rendered::note::note("a capture's drawing context could not be freed");
            }
            if !self.source.0.is_null() {
                ReleaseDC(Some(self.window), self.source);
            }
        }
    }
}

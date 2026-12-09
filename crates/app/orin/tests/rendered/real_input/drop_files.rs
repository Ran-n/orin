// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:33.970455
//+ Revised: 	2026/11/30 03:59:33.970455
// -----------------------------------------------------------------------------

//! A file dragged and dropped with the real mouse, through Windows' own drag and drop: the shell
//! makes the file's data object, as File Explorer does for a dragged file, and its drag loop
//! follows the real cursor and button to the drop.

use super::{RealInput, STEP, gestures::mouse};
use anyhow::{Context, Result, anyhow};
use std::{path::Path, sync::mpsc, thread};
use windows::{
    Win32::{
        System::{
            Com::IDataObject,
            Ole::{DROPEFFECT_COPY, OleInitialize, OleUninitialize},
        },
        UI::{
            Input::KeyboardAndMouse::{MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP},
            Shell::{BHID_DataObject, IShellItem, SHCreateItemFromParsingName, SHDoDragDrop},
        },
    },
    core::HSTRING,
};

const DROP_STEPS: i32 = 16;

impl RealInput {
    /// Press at `from`, drag `file` to `to` in steps and release there.
    pub fn drop_file(&self, file: &Path, (from, to): ((i32, i32), (i32, i32))) -> Result<()> {
        let (ready, started) = mpsc::channel();
        let (go, going) = mpsc::channel::<()>();
        let file = file.to_owned();
        // The drag loop runs on a thread of its own, as OLE wants, while this one moves the mouse.
        let dragging = thread::spawn(move || drag_loop(&file, &ready, &going));
        started
            .recv()
            .context("the drag thread")?
            .map_err(|error| anyhow!("the file's data object: {error}"))?;
        self.move_to(from)?;
        mouse(MOUSEEVENTF_LEFTDOWN, 0)?;
        go.send(()).context("start the drag")?;
        thread::sleep(STEP * 4);
        for step in 1..=DROP_STEPS {
            let x = from.0 + (to.0 - from.0) * step / DROP_STEPS;
            let y = from.1 + (to.1 - from.1) * step / DROP_STEPS;
            self.move_to((x, y))?;
        }
        thread::sleep(STEP * 4);
        mouse(MOUSEEVENTF_LEFTUP, 0)?;
        dragging
            .join()
            .map_err(|_| anyhow!("the drag thread panicked"))?
            .map_err(|error| anyhow!("the drag: {error}"))
    }
}

/// Make `file`'s data object, say so, wait for the button to be down, then run the drag.
fn drag_loop(
    file: &Path,
    ready: &mpsc::Sender<Result<(), String>>,
    going: &mpsc::Receiver<()>,
) -> Result<(), String> {
    unsafe { OleInitialize(None) }.map_err(|error| error.to_string())?;
    let dragged = data_object(file);
    let _ = ready.send(dragged.as_ref().map(|_| ()).map_err(Clone::clone));
    let result = match dragged {
        Ok(data) => going
            .recv()
            .map_err(|error| error.to_string())
            .and_then(|()| {
                unsafe { SHDoDragDrop(None, &data, None, DROPEFFECT_COPY) }
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            }),
        Err(error) => Err(error),
    };
    unsafe { OleUninitialize() };
    result
}

/// The data object File Explorer hands over for `file`.
fn data_object(file: &Path) -> Result<IDataObject, String> {
    let path = HSTRING::from(file);
    let item: IShellItem =
        unsafe { SHCreateItemFromParsingName(&path, None) }.map_err(|error| error.to_string())?;
    unsafe { item.BindToHandler(None, &BHID_DataObject) }.map_err(|error| error.to_string())
}

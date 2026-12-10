/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 23:10:24.615685
+ Revised: 	2026/12/10 08:14:13.278682
*/

//! Where sent images wait while their session is open: `<temp>/orin-<pid>/images/<session>/`,
//! readable by the current user only, so a conversation's memory doesn't grow with its images.
//!
//! A session's folder goes when the session stops, the process's folder when Orin quits, and a
//! start deletes the folders a crashed Orin left. Doesn't own: writing one image
//! (`attachments.rs`) or when a quit runs (the workspace's shutdown).

#[cfg(test)]
mod removal_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
use crate::process_folders::process_of;
pub use crate::process_folders::remove_folder;
use crate::{
    ImageAttachment, attachments,
    process_folders::{create_private, is_running, process_folder_in, sweep_in},
};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
};

/// The folder of the process's folder that holds the sessions' images.
const IMAGES: &str = "images";
/// The number the next session's folder is named with.
static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);
/// What the sweep calls the folders it deletes, in its log lines.
const KIND: &str = "image";
/// Held while a session's folder is made and while a closed session removes the emptied folders
/// above its own, which all sessions share: unheld, a closing session removed the images folder
/// another had just made, so that one's folder couldn't be made and its image stayed in memory.
static SHARED_FOLDERS: Mutex<()> = Mutex::new(());

fn shared_folders() -> std::sync::MutexGuard<'static, ()> {
    SHARED_FOLDERS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// This Orin process's folder in the system's temporary folder.
pub fn process_folder() -> PathBuf {
    process_folder_in(&std::env::temp_dir(), std::process::id())
}

/// Delete the folders that Orin processes no longer running left in the temporary folder, as a
/// crash does; returns how many went. Each is logged; one that can't be deleted is logged and
/// skipped, so it doesn't keep the rest.
pub fn sweep_leftovers() -> io::Result<usize> {
    sweep_leftovers_in(&std::env::temp_dir(), is_running)
}

fn sweep_leftovers_in(temp: &Path, running: impl Fn(u32) -> bool) -> io::Result<usize> {
    sweep_in(temp, running, KIND)
}

/// One session's folder of sent images, and the folders above it that go with it once empty.
#[derive(Clone, Debug)]
pub(crate) struct ImageFolder {
    folder: PathBuf,
    /// The images folder and the process's folder, deleted after the session's when nothing else
    /// is left in them; none for a folder a test chose.
    parents: Vec<PathBuf>,
}

impl ImageFolder {
    /// A new session's folder in this process's folder; made when its first image is written.
    pub(crate) fn for_new_session() -> Self {
        let process = process_folder();
        let images = process.join(IMAGES);
        let number = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
        Self {
            folder: images.join(number.to_string()),
            parents: vec![images, process],
        }
    }

    /// The folder `folder`, alone.
    #[cfg(test)]
    pub(crate) fn at(folder: PathBuf) -> Self {
        Self {
            folder,
            parents: Vec::new(),
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.folder
    }

    /// Make the folder, and the folders above it that a closing session may be removing.
    pub(crate) fn create(&self) -> io::Result<()> {
        let _shared = shared_folders();
        create_private(&self.folder)
    }

    /// Delete the folder and its images, then the folders above it that are left empty. Failures
    /// are logged: the quit or the next start deletes what is left.
    pub(crate) fn remove(&self) {
        if let Err(error) = remove_folder(&self.folder) {
            tracing::warn!(target: "orin::agents", %error, path = %self.folder.display(), "A closed session's images could not be deleted");
            return;
        }
        let _shared = shared_folders();
        for parent in &self.parents {
            match fs::remove_dir(parent) {
                Ok(()) => {}
                // Another session's images are still there, or another session took it away.
                Err(error) if is_left_for_later(&error) => return,
                Err(error) => {
                    tracing::debug!(target: "orin::agents", %error, path = %parent.display(), "An empty image folder is left for the quit to delete");
                    return;
                }
            }
        }
    }
}

fn is_left_for_later(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::DirectoryNotEmpty | io::ErrorKind::NotFound
    )
}

/// Writes a session's sent images into its folder, each named by its number in the session.
pub(crate) struct SessionImages {
    folder: ImageFolder,
    written: usize,
}

impl SessionImages {
    pub(crate) fn new(folder: ImageFolder) -> Self {
        Self { folder, written: 0 }
    }

    /// Move the bytes of each of `images` into a file of the folder. One that can't be written
    /// stays in memory, with a warning; nothing is refused.
    pub(crate) fn keep(&mut self, images: &mut [ImageAttachment]) {
        for image in images {
            if let Err(error) = self.spill(image) {
                tracing::warn!(target: "orin::agents", %error, size = image.size, "A sent image stays in memory: it could not be written to the session's folder");
            }
        }
    }

    fn spill(&mut self, image: &mut ImageAttachment) -> io::Result<()> {
        self.folder.create()?;
        self.written += 1;
        let name = format!("{}.{}", self.written, attachments::extension(&image.mime));
        image.spill(&self.folder.path().join(name))
    }
}

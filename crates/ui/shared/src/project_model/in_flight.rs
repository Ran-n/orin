// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:59:37.684296
//+ Revised: 	2026/11/24 07:50:21.831800
// -----------------------------------------------------------------------------

//! What is being read now. Each folder and the Git status is read by one job at a time, so an
//! older answer never arrives after a newer one; a request made meanwhile is noted and read again
//! when the answer is in, however many were made.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// Whether a read in flight still answers the newest request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Asked {
    Once,
    AgainSince,
}

#[derive(Debug, Default)]
pub(super) struct InFlight {
    folders: BTreeMap<PathBuf, Asked>,
    git: Option<Asked>,
}

impl InFlight {
    /// The ones of `paths` to read now; the ones being read already are noted to read again.
    pub(super) fn start_folders(&mut self, paths: Vec<PathBuf>) -> Vec<PathBuf> {
        paths
            .into_iter()
            .filter(|path| match self.folders.get_mut(path) {
                Some(asked) => {
                    *asked = Asked::AgainSince;
                    false
                }
                None => self.folders.insert(path.clone(), Asked::Once).is_none(),
            })
            .collect()
    }

    /// Whether `path` is being read now.
    pub(super) fn is_reading(&self, path: &Path) -> bool {
        self.folders.contains_key(path)
    }

    /// The read of `path` is over. [`Asked::AgainSince`] when it must be read again.
    pub(super) fn finish_folder(&mut self, path: &Path) -> Asked {
        self.folders.remove(path).unwrap_or(Asked::Once)
    }

    /// Whether to read the Git status now; a read in flight is noted to be made again.
    pub(super) fn start_git(&mut self) -> bool {
        let idle = self.git.is_none();
        self.git = Some(if idle { Asked::Once } else { Asked::AgainSince });
        idle
    }

    /// The Git read is over. [`Asked::AgainSince`] when it must be made again.
    pub(super) fn finish_git(&mut self) -> Asked {
        self.git.take().unwrap_or(Asked::Once)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn unit_a_folder_being_read_is_not_read_twice_at_once() {
        let mut reading = InFlight::default();
        assert_eq!(reading.start_folders(paths(&["", "a"])), paths(&["", "a"]));
        assert_eq!(
            reading.start_folders(paths(&["a", "b", "b"])),
            paths(&["b"])
        );
        assert_eq!(reading.finish_folder(Path::new("a")), Asked::AgainSince);
        assert_eq!(reading.finish_folder(Path::new("")), Asked::Once);
        assert_eq!(reading.start_folders(paths(&["a"])), paths(&["a"]));
        assert_eq!(reading.finish_folder(Path::new("never asked")), Asked::Once);
    }

    #[test]
    fn unit_git_is_read_once_at_a_time_and_again_when_asked_meanwhile() {
        let mut reading = InFlight::default();
        assert!(reading.start_git());
        assert!(!reading.start_git() && !reading.start_git());
        assert_eq!(reading.finish_git(), Asked::AgainSince);
        assert!(reading.start_git());
        assert_eq!(reading.finish_git(), Asked::Once);
    }
}

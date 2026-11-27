// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 14:07:46.306272
//+ Revised: 	2026/11/25 19:50:54.184450
// -----------------------------------------------------------------------------

//! Which files lie in a submodule. The project's repository lists a submodule as one entry and none
//! of its files, so a file there looks like one Git doesn't track yet.

use super::{batches, literal_paths};
use crate::{Project, ProjectError};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// How the index marks an entry that is a submodule.
const SUBMODULE_MODE: &str = "160000 ";

/// Folders that are submodules of the project's repository.
#[derive(Default)]
pub(super) struct Submodules(BTreeSet<PathBuf>);

impl Submodules {
    /// Whether `path` lies in one of them.
    pub(super) fn hold(&self, path: &Path) -> bool {
        folders(path).any(|folder| self.0.contains(folder))
    }
}

/// The folders `path` lies in, inside the project.
fn folders(path: &Path) -> impl Iterator<Item = &Path> {
    path.ancestors()
        .skip(1)
        .filter(|folder| !folder.as_os_str().is_empty())
}

/// The submodules among `git ls-files --stage -z` records: `mode hash stage TAB path`.
fn parse(listed: &str) -> impl Iterator<Item = PathBuf> {
    listed
        .split('\0')
        .filter(|record| record.starts_with(SUBMODULE_MODE))
        .filter_map(|record| Some(PathBuf::from(record.split_once('\t')?.1)))
}

impl Project {
    /// The submodules that `paths` lie in. Git is asked only about folders with a repository of
    /// their own, which every submodule that was fetched has: there are rarely any.
    pub(super) fn submodules_around<'a>(
        &self,
        paths: impl IntoIterator<Item = &'a Path>,
    ) -> Result<Submodules, ProjectError> {
        let around: BTreeSet<&Path> = paths.into_iter().flat_map(folders).collect();
        let repositories: Vec<PathBuf> = around
            .into_iter()
            .filter(|folder| self.root().join(folder).join(".git").exists())
            .map(Path::to_owned)
            .collect();
        let mut submodules = Submodules::default();
        for batch in batches(&repositories) {
            let mut command = literal_paths(self.reading()?);
            command
                .args(["ls-files", "-z", "--stage", "--"])
                .args(batch);
            let listed = self.run(command, "ls-files --stage")?;
            submodules.0.extend(parse(&listed));
        }
        Ok(submodules)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_only_submodule_entries_are_taken() {
        let listed = "100644 ab 0\tsrc/a.rs\x00160000 cd 0\tlib/module\0";
        let submodules = Submodules(parse(listed).collect());
        assert!(submodules.hold(Path::new("lib/module/src/a.rs")));
        assert!(!submodules.hold(Path::new("lib/module")));
        assert!(!submodules.hold(Path::new("src/a.rs/b")));
    }
}

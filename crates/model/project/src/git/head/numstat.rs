// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:16.171267
//+ Revised: 	2026/11/26 15:30:43.304763
// -----------------------------------------------------------------------------

//! Lines added and removed per file since the last commit, and the same count for a file Git
//! doesn't track yet, which counts every line as added.

use super::{DIFF_HEAD, batches};
use crate::{Project, ProjectError};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

mod untracked;

/// How a file's lines changed against the last commit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineChange {
    Lines {
        added: usize,
        removed: usize,
    },
    /// Git doesn't count lines in a binary file.
    Binary,
    /// A new file past what one count reads, or one that couldn't be read, so its lines weren't
    /// counted.
    Uncounted,
}

/// The bytes of new files one count reads. Past it the rest are left uncounted, so a refresh stays
/// quick however large the files Git doesn't track yet are.
pub const LINE_COUNT_BUDGET: u64 = 64 * 1024 * 1024;

/// One listed file and its change; `None` when it no longer differs from the last commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumStat {
    pub path: PathBuf,
    pub change: Option<LineChange>,
}

/// `added\tremoved\tpath` records, NUL-separated; `-\t-` marks a binary file. Keyed by path, so
/// each listed file is found in constant time.
fn parse_numstat(output: &str) -> HashMap<PathBuf, LineChange> {
    output
        .split('\0')
        .filter_map(|record| {
            let mut fields = record.splitn(3, '\t');
            let (added, removed, path) = (fields.next()?, fields.next()?, fields.next()?);
            let change = match (added.parse(), removed.parse()) {
                (Ok(added), Ok(removed)) => LineChange::Lines { added, removed },
                _ => LineChange::Binary,
            };
            Some((PathBuf::from(path), change))
        })
        .collect()
}

impl Project {
    /// Lines added and removed in each of `paths` since the last commit, in the given order.
    pub fn git_numstat_head(&self, paths: &[PathBuf]) -> Result<Vec<NumStat>, ProjectError> {
        let paths = self.checked(paths)?;
        if paths.is_empty() {
            return Ok(Vec::new());
        }
        let mut counted = self.numstat_against_head(&paths)?;
        counted.extend(self.count_new(&paths, &counted)?);
        Ok(paths
            .into_iter()
            .map(|path| {
                let change = counted.get(&path).copied();
                NumStat { path, change }
            })
            .collect())
    }

    fn numstat_against_head(
        &self,
        paths: &[PathBuf],
    ) -> Result<HashMap<PathBuf, LineChange>, ProjectError> {
        let head = self.head()?;
        let mut counted = HashMap::new();
        for batch in batches(paths) {
            let mut command = self.reading_paths()?;
            command
                .args(DIFF_HEAD)
                .args(["--numstat", "-z", &*head, "--"])
                .args(batch);
            counted.extend(parse_numstat(&self.run(command, "diff --numstat")?));
        }
        Ok(counted)
    }

    /// The files among `paths` that Git doesn't track yet, each counted from its own text. One in
    /// a submodule isn't new: the submodule's repository tracks it, so it has no count here.
    fn count_new(
        &self,
        paths: &[PathBuf],
        counted: &HashMap<PathBuf, LineChange>,
    ) -> Result<Vec<(PathBuf, LineChange)>, ProjectError> {
        let tracked = self.tracked(paths)?;
        let untracked: Vec<&Path> = paths
            .iter()
            .filter(|&path| !counted.contains_key(path) && !tracked.contains(path))
            .filter(|path| self.root().join(path).is_file())
            .map(PathBuf::as_path)
            .collect();
        let submodules = self.submodules_around(untracked.iter().copied())?;
        let mut budget = LINE_COUNT_BUDGET;
        Ok(untracked
            .into_iter()
            .filter(|path| !submodules.hold(path))
            .filter_map(|path| Some((path.to_owned(), self.count_untracked(path, &mut budget)?)))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_numstat_records_parse_counts_and_binary_files() {
        let parsed = parse_numstat("3\t1\tsrc/a.rs\0-\t-\timage.png\0");
        assert_eq!(
            parsed.get(Path::new("src/a.rs")),
            Some(&LineChange::Lines {
                added: 3,
                removed: 1
            })
        );
        assert_eq!(
            parsed.get(Path::new("image.png")),
            Some(&LineChange::Binary)
        );
        assert_eq!(parsed.len(), 2);
        assert!(parse_numstat("").is_empty());
    }
}

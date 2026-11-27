// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:47.564142
//+ Revised: 	2026/11/18 13:03:52.300241
// -----------------------------------------------------------------------------

//! What `git status` reports: the branch, the changed files, and the ignored paths.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The status code Git gives a path it ignores.
const IGNORED: &[u8] = b"!!";

/// How a file differs from the last commit, as the Files column decorates it (like VS Code).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FileStatus {
    /// Changed, staged or not.
    Modified,
    /// New and staged.
    Added,
    /// New and not yet known to Git.
    Untracked,
    Deleted,
    Renamed,
    /// Both sides changed it in a merge.
    Conflict,
}

impl FileStatus {
    /// VS Code's one-letter badge.
    pub fn letter(self) -> &'static str {
        match self {
            Self::Modified => "M",
            Self::Added => "A",
            Self::Untracked => "U",
            Self::Deleted => "D",
            Self::Renamed => "R",
            Self::Conflict => "!",
        }
    }
}

/// The project's branch and changed files, with paths relative to the project root.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GitStatus {
    /// `None` when HEAD is detached.
    pub branch: Option<String>,
    pub files: BTreeMap<PathBuf, FileStatus>,
    /// Paths Git ignores; an ignored folder is listed once, not its contents. Kept apart from
    /// `files` because being ignored is not a change.
    pub ignored: BTreeSet<PathBuf>,
    /// Files with changes in the index (staged), as Source Control's Staged group lists them.
    pub staged: BTreeSet<PathBuf>,
    /// Files with changes in the working tree, untracked ones included (Source Control's Changes).
    pub unstaged: BTreeSet<PathBuf>,
}

impl GitStatus {
    /// The most notable status of anything inside `folder` (a conflict outranks a change).
    ///
    /// Paths order by component, so everything inside `folder` follows it in one run; reading
    /// only that run keeps each explorer row cheap in a repository with many changes.
    pub fn folder(&self, folder: &Path) -> Option<FileStatus> {
        use std::ops::Bound::{Excluded, Unbounded};
        self.files
            .range::<Path, _>((Excluded(folder), Unbounded))
            .take_while(|(path, _)| path.starts_with(folder))
            .map(|(_, status)| *status)
            .max()
    }

    /// Whether `path` is ignored by Git, itself or through an ignored folder it is inside.
    /// Whole path components are compared, so `targets` is not inside `target`.
    pub fn is_ignored(&self, path: &Path) -> bool {
        !self.ignored.is_empty()
            && path
                .ancestors()
                .any(|ancestor| self.ignored.contains(ancestor))
    }

    /// Parse `git status --porcelain=v1 -z --branch` output. `prefix` is the project folder's
    /// path inside the repository (empty at the top); entries outside it are left out.
    pub fn parse(output: &str, prefix: &str) -> Self {
        let mut status = Self::default();
        let mut fields = output.split('\0').filter(|field| !field.is_empty());
        while let Some(field) = fields.next() {
            status.apply_field(field, &mut fields, prefix);
        }
        status
    }

    /// One NUL-separated field: the branch header, or a status entry. A rename or copy is
    /// followed by the path it came from, which is consumed here.
    fn apply_field<'a>(
        &mut self,
        field: &str,
        fields: &mut impl Iterator<Item = &'a str>,
        prefix: &str,
    ) {
        if let Some(header) = field.strip_prefix("## ") {
            self.branch = branch_name(header);
            return;
        }
        let (Some(code), Some(path)) = (field.get(..2), field.get(3..)) else {
            return;
        };
        if code.bytes().any(|code| matches!(code, b'R' | b'C')) {
            fields.next();
        }
        if let Some(relative) = relative_entry(path, prefix) {
            self.record(code.as_bytes(), relative);
        }
    }

    fn record(&mut self, code: &[u8], relative: PathBuf) {
        if code == IGNORED {
            self.ignored.insert(relative);
            return;
        }
        let [index, tree] = [code[0], code[1]];
        if index != b' ' && index != b'?' {
            self.staged.insert(relative.clone());
        }
        if tree != b' ' {
            self.unstaged.insert(relative.clone());
        }
        self.files.insert(relative, file_status(code));
    }
}

/// What the two status letters (index, then working tree) mean for the Files column.
fn file_status(code: &[u8]) -> FileStatus {
    match code {
        [b'?', b'?'] => FileStatus::Untracked,
        [b'U', _] | [_, b'U'] | [b'A', b'A'] | [b'D', b'D'] => FileStatus::Conflict,
        [b'R', _] | [_, b'R'] | [b'C', _] | [_, b'C'] => FileStatus::Renamed,
        [b'D', _] | [_, b'D'] => FileStatus::Deleted,
        [b'A', _] => FileStatus::Added,
        _ => FileStatus::Modified,
    }
}

/// An entry's path relative to the project folder, or `None` when it lies outside it.
fn relative_entry(path: &str, prefix: &str) -> Option<PathBuf> {
    let relative = path.strip_prefix(prefix)?.trim_end_matches('/');
    (!relative.is_empty()).then(|| PathBuf::from(relative))
}

pub(super) fn branch_name(header: &str) -> Option<String> {
    let header = header
        .strip_prefix("No commits yet on ")
        .or_else(|| header.strip_prefix("Initial commit on "))
        .unwrap_or(header);
    if header.starts_with("HEAD (no branch)") {
        return None;
    }
    let name = header.split("...").next()?.split(' ').next()?;
    (!name.is_empty()).then(|| name.to_owned())
}

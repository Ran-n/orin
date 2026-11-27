// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 05:38:13.535022
//+ Revised: 	2026/11/24 07:49:08.179844
// -----------------------------------------------------------------------------

//! Whether an open document still matches its file on disk: the file changed under unsaved edits
//! (a conflict), or a save's acknowledgement did not match the document (diverged). Both can hold
//! at once, so the state is one value with a variant for each combination.

/// The document's agreement with the disk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiskState {
    #[default]
    InSync,
    Conflict,
    Diverged,
    ConflictAndDiverged,
}

impl DiskState {
    /// The file changed on disk under unsaved edits.
    pub fn conflict(self) -> bool {
        matches!(self, Self::Conflict | Self::ConflictAndDiverged)
    }

    /// A save's acknowledgement did not match the document; the warning stays until a reload.
    pub fn diverged(self) -> bool {
        matches!(self, Self::Diverged | Self::ConflictAndDiverged)
    }

    /// The same state, with the file seen as changed under unsaved edits.
    pub fn with_conflict(self) -> Self {
        match self {
            Self::InSync | Self::Conflict => Self::Conflict,
            Self::Diverged | Self::ConflictAndDiverged => Self::ConflictAndDiverged,
        }
    }

    /// The same state, with the file no longer seen as changed.
    pub fn without_conflict(self) -> Self {
        match self {
            Self::Conflict => Self::InSync,
            Self::ConflictAndDiverged => Self::Diverged,
            Self::InSync | Self::Diverged => self,
        }
    }

    /// The same state, with the save's acknowledgement seen as not matching the document.
    pub fn with_divergence(self) -> Self {
        match self {
            Self::InSync | Self::Diverged => Self::Diverged,
            Self::Conflict | Self::ConflictAndDiverged => Self::ConflictAndDiverged,
        }
    }

    /// The same state, with the divergence no longer seen.
    pub fn without_divergence(self) -> Self {
        match self {
            Self::Diverged => Self::InSync,
            Self::ConflictAndDiverged => Self::Conflict,
            Self::InSync | Self::Conflict => self,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DiskState;

    #[test]
    fn unit_each_flag_is_kept_when_the_other_changes() {
        let state = DiskState::InSync.with_divergence().with_conflict();
        assert!(state.conflict() && state.diverged());
        let cleared = state.without_conflict();
        assert!(!cleared.conflict() && cleared.diverged());
        assert_eq!(cleared.without_divergence(), DiskState::InSync);
    }
}

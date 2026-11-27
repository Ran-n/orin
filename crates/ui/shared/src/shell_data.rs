// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:13:05.505607
//+ Revised: 	2026/11/18 09:38:08.561546
// -----------------------------------------------------------------------------

//! Plain data the window and its components pass each other: which menu a component asks the
//! window to open, and the folder the window gives shells and agents to start in.

use orin_settings::RegionId;
use std::path::PathBuf;

/// A menu the window opens under a control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Menu {
    Account,
    Editor,
    Project,
    NewAgent,
    /// A region header's … menu.
    Region(RegionId),
    /// Choices for one option (such as the model) of the agent session at `session`.
    AgentOption {
        session: usize,
        option: String,
    },
    /// An editor tab's right-click menu: the tab's group and file.
    Tab {
        group: usize,
        path: PathBuf,
    },
}

/// The folder shells start in, and the project generation it belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellFolder {
    pub root: PathBuf,
    pub generation: u64,
}

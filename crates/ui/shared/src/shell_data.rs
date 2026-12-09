/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 00:13:05.505607
+ Revised: 	2026/12/02 16:35:31.138362
*/

//! Plain data the window and its components pass each other: which menu a component asks the
//! window to open, and the folder the window gives shells and agents to start in, or a chat's own.

use orin_settings::RegionId;
use std::path::{Path, PathBuf};

/// A menu the window opens under a control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Menu {
    Account,
    Editor,
    Project,
    NewAgent,
    /// The open project's past sessions, from the history button beside + New agent.
    History,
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
    /// A file or folder row's right-click menu (Files, Source Control): its path in the project.
    FileRow {
        path: PathBuf,
    },
    /// An agent session's right-click menu, from its row in the agents list or its tab.
    AgentRow {
        session: usize,
        spot: RenameSpot,
    },
}

/// Where a session's title becomes a field when it is renamed: in the agents list's row, or in
/// the session's tab (Workbench or Mission control), whichever its menu was opened from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenameSpot {
    Row,
    Tab,
}

impl Menu {
    /// Whether typing in the menu filters its rows, as the history menu's search does.
    pub fn filters(&self) -> bool {
        matches!(self, Self::History)
    }
}

/// The folder shells start in, and the project generation it belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellFolder {
    pub root: PathBuf,
    pub generation: u64,
}

/// Where an agent session works: in the open project's folder, or in a plain chat's own folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Workplace {
    /// The open project's folder, of the project generation the session belongs to.
    Project(ShellFolder),
    /// A chat's own scratch folder: it belongs to no project.
    Chat(PathBuf),
}

impl Workplace {
    /// The folder the session's engine runs in.
    pub fn root(&self) -> &Path {
        match self {
            Self::Project(folder) => &folder.root,
            Self::Chat(folder) => folder,
        }
    }

    /// The chat's folder, when the session is a chat.
    pub fn chat(&self) -> Option<&Path> {
        match self {
            Self::Chat(folder) => Some(folder),
            Self::Project(_) => None,
        }
    }

    pub fn is_chat(&self) -> bool {
        self.chat().is_some()
    }
}

/// The file open in the editor group last used, and the lines selected in it, as they would go
/// with the next message to an agent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenDocument {
    /// Relative to the project.
    pub path: PathBuf,
    /// The selected lines, counted from 1, first and last included; `None` without a selection.
    pub lines: Option<(usize, usize)>,
    /// The selected text; `None` without a selection, or when it is longer than can be sent.
    pub selected: Option<String>,
}

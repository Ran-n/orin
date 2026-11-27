// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:42.495456
//+ Revised: 	2026/11/18 20:22:36.213097
// -----------------------------------------------------------------------------

//! The role of a folder, from its name, with the icon and colour that show it.

use crate::{
    assets::Icon,
    theme::{self, Palette},
};

/// Whether a folder's children are shown in the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderState {
    Open,
    Closed,
}

/// The role of a folder, by its own name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FolderKind {
    Source,
    Tests,
    Docs,
    Git,
    Assets,
    Config,
    /// Generated build output; drawn dimmed when Git can't say what is ignored.
    Output,
    Plain,
}

const FOLDER_RULES: &[(&[&str], FolderKind)] = &[
    (&["src", "source", "lib", "app"], FolderKind::Source),
    (&["tests", "test", "spec", "__tests__"], FolderKind::Tests),
    (&["docs", "doc", "documentation"], FolderKind::Docs),
    (&[".git", ".github", ".gitlab", ".forgejo"], FolderKind::Git),
    (
        &["assets", "static", "public", "images", "icons", "resources"],
        FolderKind::Assets,
    ),
    (
        &[".vscode", ".idea", ".claude", ".cargo", "config", ".config"],
        FolderKind::Config,
    ),
    (
        &[
            "target",
            "build",
            "dist",
            "out",
            "node_modules",
            ".venv",
            "venv",
            "__pycache__",
        ],
        FolderKind::Output,
    ),
];

impl FolderKind {
    #[cfg(test)]
    pub const ALL: [FolderKind; 8] = [
        FolderKind::Source,
        FolderKind::Tests,
        FolderKind::Docs,
        FolderKind::Git,
        FolderKind::Assets,
        FolderKind::Config,
        FolderKind::Output,
        FolderKind::Plain,
    ];

    /// Well-known folders keep their glyph when open (Lucide has no open variants of them); the
    /// chevron shows the state.
    pub fn icon(self, state: FolderState) -> Icon {
        match self {
            FolderKind::Source => Icon::SourceFolder,
            FolderKind::Tests => Icon::TestsFolder,
            FolderKind::Docs => Icon::DocsFolder,
            FolderKind::Git => Icon::GitFolder,
            FolderKind::Assets => Icon::AssetsFolder,
            FolderKind::Config => Icon::ConfigFolder,
            FolderKind::Output => Icon::OutputFolder,
            FolderKind::Plain => match state {
                FolderState::Open => Icon::OpenFolder,
                FolderState::Closed => Icon::Folder,
            },
        }
    }

    pub fn color(self, palette: &Palette) -> u32 {
        match self {
            FolderKind::Source => palette.accent,
            FolderKind::Tests => palette.syntax.type_name,
            FolderKind::Docs => palette.syntax.link,
            FolderKind::Git => palette.syntax.string,
            FolderKind::Assets => palette.syntax.number,
            FolderKind::Config => palette.muted,
            FolderKind::Output => palette.faint,
            FolderKind::Plain => palette.walnut,
        }
    }
}

/// The role of the folder called `name`, at any depth, ignoring case.
pub fn folder_kind_for(name: &str) -> FolderKind {
    FOLDER_RULES
        .iter()
        .find(|(names, _)| names.iter().any(|known| known.eq_ignore_ascii_case(name)))
        .map_or(FolderKind::Plain, |&(_, kind)| kind)
}

/// The glyph and active-theme colour for the folder called `name`.
pub fn folder_icon(name: &str, state: FolderState) -> (Icon, u32) {
    let kind = folder_kind_for(name);
    (kind.icon(state), kind.color(theme::colors()))
}

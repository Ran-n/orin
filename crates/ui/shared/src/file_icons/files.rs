// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:42.429951
//+ Revised: 	2026/11/17 17:55:45.872934
// -----------------------------------------------------------------------------

//! The kind of a file, from its name, with the icon and colour that show it.

use super::file_rules::{EXTENSION_RULES, NAME_RULES, STEM_RULES};
use crate::{
    assets::Icon,
    theme::{self, Palette},
};

/// Files that start with this hold environment settings, whatever follows.
const ENV_PREFIX: &str = ".env";

/// What kind of file a name denotes, by well-known name first and then by extension.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileKind {
    Readme,
    License,
    Changelog,
    Contributing,
    People,
    Git,
    Lock,
    Build,
    Code,
    Web,
    Script,
    Document,
    Config,
    Data,
    Image,
    Archive,
    Secret,
    Plain,
}

impl FileKind {
    #[cfg(test)]
    pub const ALL: [FileKind; 18] = [
        FileKind::Readme,
        FileKind::License,
        FileKind::Changelog,
        FileKind::Contributing,
        FileKind::People,
        FileKind::Git,
        FileKind::Lock,
        FileKind::Build,
        FileKind::Code,
        FileKind::Web,
        FileKind::Script,
        FileKind::Document,
        FileKind::Config,
        FileKind::Data,
        FileKind::Image,
        FileKind::Archive,
        FileKind::Secret,
        FileKind::Plain,
    ];

    pub fn icon(self) -> Icon {
        match self {
            FileKind::Readme => Icon::Info,
            FileKind::License => Icon::License,
            FileKind::Changelog => Icon::History,
            FileKind::Contributing => Icon::Guide,
            FileKind::People => Icon::People,
            FileKind::Git => Icon::GitBranch,
            FileKind::Lock => Icon::LockFile,
            FileKind::Build => Icon::BuildFile,
            FileKind::Code | FileKind::Web => Icon::Code,
            FileKind::Script => Icon::ScriptFile,
            FileKind::Document => Icon::TextFile,
            FileKind::Config => Icon::ConfigFile,
            FileKind::Data => Icon::DataFile,
            FileKind::Image => Icon::ImageFile,
            FileKind::Archive => Icon::ArchiveFile,
            FileKind::Secret => Icon::KeyFile,
            FileKind::Plain => Icon::File,
        }
    }

    pub fn color(self, palette: &Palette) -> u32 {
        let syntax = &palette.syntax;
        match self {
            FileKind::Readme | FileKind::Document => syntax.link,
            FileKind::License | FileKind::People => palette.error,
            // Gruvbox's grey comment colour is too faint on the light panel, so neither uses it.
            FileKind::Changelog | FileKind::Git => syntax.string,
            FileKind::Script => syntax.function,
            FileKind::Contributing | FileKind::Lock | FileKind::Secret => palette.warning,
            FileKind::Build | FileKind::Config => syntax.type_name,
            FileKind::Code => syntax.keyword,
            // Web shares Code's glyph, so it must never share its colour too.
            FileKind::Web if syntax.tag == syntax.keyword => syntax.string,
            FileKind::Web => syntax.tag,
            FileKind::Data => syntax.function,
            FileKind::Image => syntax.number,
            FileKind::Archive => palette.walnut,
            FileKind::Plain => palette.muted,
        }
    }
}

/// The kind of the file called `name` (its own name, not a path). Pure and allocation-free,
/// ignoring ASCII case: it runs for every visible row on every frame.
pub fn kind_for(name: &str) -> FileKind {
    if let Some(kind) = by_name(name) {
        return kind;
    }
    // Well-known names beat document extensions (`README.md`), but not real code: `history.rs`
    // is source, not a changelog.
    match (by_stem(name), by_extension(name)) {
        (Some(kind), None | Some(FileKind::Document)) => kind,
        (_, Some(kind)) => kind,
        (None, None) if is_env_file(name) => FileKind::Config,
        (None, None) => FileKind::Plain,
    }
}

fn by_name(name: &str) -> Option<FileKind> {
    NAME_RULES
        .iter()
        .find(|(rule, _)| rule.eq_ignore_ascii_case(name))
        .map(|&(_, kind)| kind)
}

fn by_extension(name: &str) -> Option<FileKind> {
    let (_, extension) = name.rsplit_once('.')?;
    EXTENSION_RULES
        .iter()
        .find(|(extensions, _)| {
            extensions
                .iter()
                .any(|known| known.eq_ignore_ascii_case(extension))
        })
        .map(|&(_, kind)| kind)
}

fn by_stem(name: &str) -> Option<FileKind> {
    let stem = name.split('.').next().unwrap_or_default();
    STEM_RULES
        .iter()
        .find(|(rule, _)| stem.eq_ignore_ascii_case(rule) || is_variant(stem, rule))
        .map(|&(_, kind)| kind)
}

/// Whether `stem` is `rule` followed by a `-` variant, such as `LICENSE-MIT`.
fn is_variant(stem: &str, rule: &str) -> bool {
    // `rule` is ASCII, so its length is a character boundary in a matching stem.
    stem.get(..rule.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(rule) && stem[rule.len()..].starts_with('-'))
}

fn is_env_file(name: &str) -> bool {
    name.get(..ENV_PREFIX.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(ENV_PREFIX))
}

/// The glyph and active-theme colour for the file called `name`: the one entry point both views
/// use. The colour is looked up at render time, so theme changes apply on the next frame.
pub fn file_icon(name: &str) -> (Icon, u32) {
    let kind = kind_for(name);
    (kind.icon(), kind.color(theme::colors()))
}

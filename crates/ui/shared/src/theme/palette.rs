// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:45.642123
//+ Revised: 	2026/11/18 09:38:08.681285
// -----------------------------------------------------------------------------

//! The colours a theme defines, and the palette of each theme.

use super::palettes::{DARK, GRUVBOX_DARK, GRUVBOX_LIGHT, LIGHT};
use orin_settings::Theme;
use orin_syntax::Token;

/// Every colour the interface uses, as `0xRRGGBB` (or `0xRRGGBBAA` for the overlays).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    // Surfaces, from the window background up.
    pub background: u32,
    pub panel: u32,
    pub raised: u32,
    pub hover: u32,
    pub active: u32,
    pub border: u32,
    // Text.
    pub text: u32,
    pub soft_text: u32,
    pub muted: u32,
    pub faint: u32,
    // Accents.
    pub accent: u32,
    pub accent_hover: u32,
    pub on_accent: u32,
    pub walnut: u32,
    pub error: u32,
    pub error_surface: u32,
    pub added_surface: u32,
    pub removed_surface: u32,
    pub warning: u32,
    // Disabled controls are dimmed in both background and label.
    pub disabled_bg: u32,
    pub disabled_text: u32,
    // Translucent overlays (RGBA).
    pub selection: u32,
    pub cursor: u32,
    /// Code colours, by kind of token.
    pub syntax: SyntaxColors,
    /// Files column colours for Git changes, as VS Code decorates them.
    pub git: GitColors,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GitColors {
    pub modified: u32,
    /// Added and untracked files.
    pub added: u32,
    pub deleted: u32,
    pub conflict: u32,
    /// Names of paths Git ignores, greyed like VS Code's `ignoredResourceForeground`. Not a
    /// change, so [`GitColors::color`] never returns it.
    pub ignored: u32,
}

impl GitColors {
    pub fn color(&self, status: orin_project::FileStatus) -> u32 {
        use orin_project::FileStatus;
        match status {
            FileStatus::Modified | FileStatus::Renamed => self.modified,
            FileStatus::Added | FileStatus::Untracked => self.added,
            FileStatus::Deleted => self.deleted,
            FileStatus::Conflict => self.conflict,
        }
    }
}

/// Code token colours, in the spirit of the theme each palette comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SyntaxColors {
    pub comment: u32,
    pub string: u32,
    pub keyword: u32,
    pub number: u32,
    pub constant: u32,
    pub function: u32,
    pub type_name: u32,
    pub variable: u32,
    pub operator: u32,
    pub tag: u32,
    pub attribute: u32,
    pub heading: u32,
    pub link: u32,
}

impl SyntaxColors {
    pub fn color(&self, token: Token) -> u32 {
        match token {
            Token::Comment => self.comment,
            Token::String => self.string,
            Token::Keyword => self.keyword,
            Token::Number => self.number,
            Token::Constant => self.constant,
            Token::Function => self.function,
            Token::Type => self.type_name,
            Token::Variable => self.variable,
            Token::Operator => self.operator,
            Token::Tag => self.tag,
            Token::Attribute => self.attribute,
            Token::Heading => self.heading,
            Token::Link => self.link,
        }
    }
}

pub fn palette(theme: Theme) -> &'static Palette {
    match theme {
        Theme::GruvboxDark => &GRUVBOX_DARK,
        Theme::GruvboxLight => &GRUVBOX_LIGHT,
        Theme::Dark => &DARK,
        Theme::Light => &LIGHT,
    }
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:42.628082
//+ Revised: 	2026/11/24 07:49:16.541364
// -----------------------------------------------------------------------------

//! Which icon a file or folder name gets, and that no two kinds look the same. The colours' contrast
//! belongs to the theme's tests.

use super::{files::kind_for, *};
use crate::{assets::Icon, theme};
use orin_settings::Theme;

#[test]
fn unit_well_known_names_beat_extensions() {
    for (name, kind) in [
        ("README.md", FileKind::Readme),
        ("LICENSE", FileKind::License),
        ("LICENSE-MIT", FileKind::License),
        ("LICENSE.txt", FileKind::License),
        ("CHANGELOG.md", FileKind::Changelog),
        ("CONTRIBUTING.md", FileKind::Contributing),
        ("CONTRIBUTORS", FileKind::People),
        ("Cargo.lock", FileKind::Lock),
        ("package-lock.json", FileKind::Lock),
        (".gitignore", FileKind::Git),
        ("Dockerfile", FileKind::Build),
        ("Dockerfile.dev", FileKind::Build),
    ] {
        assert_eq!(kind_for(name), kind, "{name}");
    }
}

#[test]
fn unit_code_extensions_beat_well_known_stems() {
    assert_eq!(kind_for("history.rs"), FileKind::Code);
    assert_eq!(kind_for("authors.json"), FileKind::Data);
}

#[test]
fn unit_extensions_choose_the_category() {
    for (name, kind) in [
        ("main.rs", FileKind::Code),
        ("index.html", FileKind::Web),
        ("run.ps1", FileKind::Script),
        ("notes.txt", FileKind::Document),
        ("rust-toolchain.toml", FileKind::Config),
        ("data.json", FileKind::Data),
        ("logo.svg", FileKind::Image),
        ("x.tar.gz", FileKind::Archive),
        ("id.pem", FileKind::Secret),
    ] {
        assert_eq!(kind_for(name), kind, "{name}");
    }
}

#[test]
fn unit_matching_ignores_case() {
    assert_eq!(kind_for("README.MD"), FileKind::Readme);
    assert_eq!(kind_for("readme"), FileKind::Readme);
    assert_eq!(kind_for("Photo.PNG"), FileKind::Image);
    assert_eq!(kind_for("MAKEFILE"), FileKind::Build);
}

#[test]
fn unit_dotfiles_and_unknown_names() {
    assert_eq!(kind_for(".env"), FileKind::Config);
    assert_eq!(kind_for(".env.local"), FileKind::Config);
    assert_eq!(kind_for(".editorconfig"), FileKind::Config);
    for name in ["notes", "a.unknownext", "", "."] {
        assert_eq!(kind_for(name), FileKind::Plain, "{name:?}");
    }
}

#[test]
fn unit_every_kind_has_a_glyph_in_the_asset_table() {
    for kind in FileKind::ALL {
        assert!(Icon::ALL.contains(&kind.icon()), "{kind:?}");
    }
    for kind in FolderKind::ALL {
        for state in [FolderState::Closed, FolderState::Open] {
            assert!(Icon::ALL.contains(&kind.icon(state)), "{kind:?}");
        }
    }
}

#[test]
fn unit_kinds_are_distinguishable_in_every_theme() {
    for theme in Theme::ALL {
        let palette = theme::palette(theme);
        let looks: Vec<(Icon, u32)> = FileKind::ALL
            .iter()
            .map(|kind| (kind.icon(), kind.color(palette)))
            .collect();
        for (index, look) in looks.iter().enumerate() {
            assert!(
                !looks[index + 1..].contains(look),
                "{theme:?}: {:?} looks like another kind",
                FileKind::ALL[index]
            );
        }
    }
}

#[test]
fn unit_well_known_folders() {
    for (name, kind) in [
        ("src", FolderKind::Source),
        ("SRC", FolderKind::Source),
        ("Tests", FolderKind::Tests),
        ("tests", FolderKind::Tests),
        ("docs", FolderKind::Docs),
        (".github", FolderKind::Git),
        ("assets", FolderKind::Assets),
        (".cargo", FolderKind::Config),
        ("target", FolderKind::Output),
        ("node_modules", FolderKind::Output),
        ("misc", FolderKind::Plain),
    ] {
        assert_eq!(folder_kind_for(name), kind, "{name}");
    }
}

#[test]
fn unit_plain_folder_opens() {
    assert_eq!(FolderKind::Plain.icon(FolderState::Closed), Icon::Folder);
    assert_eq!(FolderKind::Plain.icon(FolderState::Open), Icon::OpenFolder);
    assert_eq!(folder_icon("misc", FolderState::Open).0, Icon::OpenFolder);
}

#[test]
fn unit_well_known_folders_keep_their_glyph_when_open() {
    for kind in FolderKind::ALL {
        if kind != FolderKind::Plain {
            assert_eq!(
                kind.icon(FolderState::Open),
                kind.icon(FolderState::Closed),
                "{kind:?}"
            );
        }
    }
}

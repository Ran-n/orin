/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:32.798770
+ Revised: 	2026/12/27 03:49:32.798770
*/

//! Each error says on screen, in English, what it says in the log, and has its Galician.

use super::{FileFault, GitFailure};
use crate::{ProjectError, RevertError, io_error};
use orin_i18n::{Language, within};
use std::{
    io::{self, ErrorKind},
    path::Path,
};

fn faults() -> Vec<FileFault> {
    vec![
        FileFault::NotText,
        FileFault::Folder,
        #[cfg(windows)]
        FileFault::KeptAside {
            error: ErrorKind::PermissionDenied.into(),
            kept: "main.rs.new".into(),
        },
    ]
}

fn errors() -> Vec<ProjectError> {
    let git = [
        GitFailure::NotInstalled,
        GitFailure::Unfinished,
        GitFailure::NotListed,
        GitFailure::UnreadableFilter,
        GitFailure::Filtered,
    ];
    let faults = faults().into_iter().map(|fault| {
        let source = io::Error::new(ErrorKind::InvalidInput, fault);
        io_error(Path::new("main.rs"), source)
    });
    let mut errors = vec![
        ProjectError::InvalidPath,
        ProjectError::OutsideRoot,
        ProjectError::NotDirectory,
        ProjectError::TooLarge,
        ProjectError::Binary,
        ProjectError::Encoding,
        ProjectError::Conflict,
        ProjectError::Submodule,
    ];
    errors.extend(git.map(ProjectError::Git));
    errors.extend(faults);
    errors
}

fn undo_errors() -> [RevertError; 5] {
    [
        RevertError::NoEdits,
        RevertError::NotFound,
        RevertError::FoundTwice,
        RevertError::Shortened,
        RevertError::Tracked,
    ]
}

#[test]
fn unit_the_screen_says_in_english_what_the_log_does() {
    let undo = undo_errors();
    let project = errors().into_iter().map(RevertError::Project);
    for error in undo.into_iter().chain(project) {
        assert_eq!(error.sentence(), error.to_string());
        let galician = within(Language::Galician, || error.sentence());
        assert_ne!(galician, error.to_string());
    }
}

#[test]
fn unit_a_reason_of_orins_own_is_said_in_galician_inside_the_error() {
    let source = io::Error::new(ErrorKind::InvalidInput, FileFault::NotText);
    let error = io_error(Path::new("a.rs"), source);
    within(Language::Galician, || {
        assert_eq!(
            error.sentence(),
            "Erro ao ler ou gardar a.rs: Só se poden abrir ficheiros de texto normais"
        );
        let git = ProjectError::Git(GitFailure::NotInstalled);
        assert_eq!(git.sentence(), "Fallou Git: Git non está instalado.");
    });
}

#[test]
fn unit_what_git_and_the_system_said_is_passed_on() {
    let git = ProjectError::Git("fatal: bad object HEAD".into());
    let system: io::Error = ErrorKind::PermissionDenied.into();
    let reason = system.to_string();
    let io = io_error(Path::new("a.rs"), system);
    within(Language::Galician, || {
        assert_eq!(git.sentence(), "Fallou Git: fatal: bad object HEAD");
        assert!(io.sentence().ends_with(&reason), "{}", io.sentence());
    });
}

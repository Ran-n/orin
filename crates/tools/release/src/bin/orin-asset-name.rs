// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 22:43:38.264226
//+ Revised: 	2026/11/25 19:51:02.605514
// -----------------------------------------------------------------------------

//! Print a release asset's file name, so the release workflow never spells out the naming rule.
//!
//! `orin-asset-name <target>` prints this version's portable asset for `<target>`; with no target
//! it prints the asset of the target this binary was built for (`ORIN_RELEASE_TARGET`).
//! `--legacy` prints the older name the same build is also published under, for copies from
//! before the `-portable` names; `--setup` prints the installer's.

use orin_update::target::{
    TARGETS, asset_name, current_version, installer_name, legacy_asset_name, release_target,
};
use std::process::ExitCode;

/// Which of a build's published names to print.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NameForm {
    /// The `-portable` name this version reads.
    Portable,
    /// The older name copies from before the `-portable` names read.
    Legacy,
    /// The installer's name.
    Setup,
}

impl NameForm {
    /// The form `argument` asks for, if it is one.
    fn asked_for(argument: &str) -> Option<Self> {
        match argument {
            "--legacy" => Some(Self::Legacy),
            "--setup" => Some(Self::Setup),
            _ => None,
        }
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match asked_name(&arguments, release_target()) {
        Ok(name) => {
            println!("{name}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// The name `arguments` ask for: at most one form, then at most one target. Anything more is refused,
/// because leaving it out would print a name nobody asked for.
fn asked_name(arguments: &[&str], built_for: Option<&str>) -> Result<String, String> {
    let (form, rest) = match arguments {
        [first, rest @ ..] => match NameForm::asked_for(first) {
            Some(form) => (form, rest),
            None => (NameForm::Portable, arguments),
        },
        [] => (NameForm::Portable, arguments),
    };
    let given = match rest {
        [] => None,
        [target] => Some(*target),
        _ => return Err(usage()),
    };
    chosen_target(given, built_for).map(|target| printed_name(form, target))
}

fn usage() -> String {
    format!(
        "Usage: orin-asset-name [--legacy | --setup] <target>   (one of {})",
        TARGETS.join(", ")
    )
}

/// This version's asset name for `target`, in the form asked for.
fn printed_name(form: NameForm, target: &str) -> String {
    let version = current_version();
    match form {
        NameForm::Legacy => legacy_asset_name(&version, target),
        NameForm::Portable => asset_name(&version, target),
        NameForm::Setup => installer_name(&version, target),
    }
}

/// The target named on the command line, or the one this binary was built for; an error message
/// when there is neither or the name isn't a supported target.
fn chosen_target<'a>(
    given: Option<&'a str>,
    built_for: Option<&'a str>,
) -> Result<&'a str, String> {
    let Some(target) = given.or(built_for) else {
        return Err(usage());
    };
    if !TARGETS.contains(&target) {
        let targets = TARGETS.join(", ");
        return Err(format!(
            "Unknown target {target}; expected one of {targets}"
        ));
    }
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_a_named_target_wins_over_the_one_built_for() {
        assert_eq!(
            chosen_target(Some("windows-x86_64"), Some("linux-x86_64")),
            Ok("windows-x86_64")
        );
    }

    #[test]
    fn unit_the_built_for_target_is_used_when_none_is_named() {
        assert_eq!(
            chosen_target(None, Some("macos-aarch64")),
            Ok("macos-aarch64")
        );
    }

    #[test]
    fn unit_no_target_named_or_built_for_prints_the_usage() {
        let message = chosen_target(None, None).unwrap_err();
        assert!(message.starts_with("Usage: orin-asset-name"), "{message}");
        assert!(message.contains("linux-x86_64"), "{message}");
    }

    #[test]
    fn unit_an_unsupported_target_is_refused_and_the_supported_ones_listed() {
        let message = chosen_target(Some("plan9-mips"), Some("linux-x86_64")).unwrap_err();
        assert!(
            message.starts_with("Unknown target plan9-mips"),
            "{message}"
        );
        assert!(message.ends_with(&TARGETS.join(", ")), "{message}");
    }

    #[test]
    fn unit_setup_asks_for_the_installers_name() {
        assert_eq!(NameForm::asked_for("--setup"), Some(NameForm::Setup));
        assert_eq!(NameForm::asked_for("--legacy"), Some(NameForm::Legacy));
        assert_eq!(NameForm::asked_for("linux-x86_64"), None);
        assert_eq!(
            printed_name(NameForm::Setup, "macos-aarch64"),
            installer_name(&current_version(), "macos-aarch64")
        );
    }

    #[test]
    fn unit_legacy_asks_for_the_older_name_and_the_default_for_the_portable_one() {
        let version = current_version();
        assert_eq!(
            printed_name(NameForm::Legacy, "linux-x86_64"),
            legacy_asset_name(&version, "linux-x86_64")
        );
        assert_eq!(
            printed_name(NameForm::Portable, "linux-x86_64"),
            asset_name(&version, "linux-x86_64")
        );
    }
}

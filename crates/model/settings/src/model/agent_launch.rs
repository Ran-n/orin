/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.291050
+ Revised: 	2026/12/02 16:35:20.291050
*/

//! Settings › Agents › Launch: the environment variables each agent starts with, and a program it
//! is started through (a sandbox, `direnv exec`). Kept on this computer only, since a value may
//! be a secret; the log and `Debug` name the variables, never their values.

use serde::{Deserialize, Serialize};
use std::{fmt, path::PathBuf};

/// The most variables an agent can be given.
pub const MAX_LAUNCH_VARIABLES: usize = 32;
/// The longest a variable's name or value can be, in characters.
pub const MAX_LAUNCH_TEXT: usize = 4096;
/// Why a typed name isn't used.
pub const NOT_A_NAME: &str = "Not a variable name";
/// Why `PATH` isn't taken from the list.
pub const PATH_REFUSED: &str = "Orin sets PATH; add tool folders in Settings › Accounts instead";

/// One variable as typed: a name and its value.
#[derive(Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct LaunchVariable {
    pub name: String,
    pub value: String,
}

/// How one agent is started: the variables added to its environment, and the program it is run
/// through, with its command and arguments after.
#[derive(Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct AgentLaunch {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub env: Vec<LaunchVariable>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrapper: Option<PathBuf>,
}

/// Why `name` can't be set: not a name (`[A-Za-z_][A-Za-z0-9_]*`), or `PATH`, which Orin builds
/// from its tool folders. A blank name is a row not filled in yet, so it has no problem; it is
/// left out all the same.
pub fn name_problem(name: &str) -> Option<&'static str> {
    if name.is_empty() {
        return None;
    }
    let mut characters = name.chars();
    let starts = characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_');
    if !starts || !characters.all(|rest| rest.is_ascii_alphanumeric() || rest == '_') {
        return Some(NOT_A_NAME);
    }
    // Windows reads `Path` and `PATH` as one variable.
    name.eq_ignore_ascii_case("PATH").then_some(PATH_REFUSED)
}

impl AgentLaunch {
    /// Nothing is set: the agent starts as it always did.
    pub fn is_empty(&self) -> bool {
        self.env.is_empty() && self.wrapper.is_none()
    }

    /// The variables that are set when the agent starts: those with a good name.
    pub fn usable(&self) -> impl Iterator<Item = (&str, &str)> {
        self.env
            .iter()
            .filter(|variable| !variable.name.is_empty() && name_problem(&variable.name).is_none())
            .map(|variable| (variable.name.as_str(), variable.value.as_str()))
    }

    /// Only what Orin could have written: few enough variables, each short and free of the
    /// characters an environment can't hold.
    pub fn is_valid(&self) -> bool {
        let fits = |text: &str| text.chars().count() <= MAX_LAUNCH_TEXT && !text.contains('\0');
        let variables = self.env.len() <= MAX_LAUNCH_VARIABLES
            && self.env.iter().all(|variable| {
                fits(&variable.name) && fits(&variable.value) && !variable.name.contains('=')
            });
        let wrapper = self
            .wrapper
            .as_ref()
            .is_none_or(|path| super::savable::path_fits(path));
        variables && wrapper
    }
}

/// Names only: a value may be a secret.
impl fmt::Debug for LaunchVariable {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LaunchVariable")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for AgentLaunch {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AgentLaunch")
            .field("env", &self.env)
            .field("wrapper", &self.wrapper)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::{AgentLaunch, LaunchVariable, NOT_A_NAME, PATH_REFUSED, name_problem};

    fn variable(name: &str, value: &str) -> LaunchVariable {
        LaunchVariable {
            name: name.into(),
            value: value.into(),
        }
    }

    #[test]
    fn unit_good_names_pass_and_bad_ones_say_why() {
        for good in ["ANTHROPIC_BASE_URL", "_x", "a1", ""] {
            assert_eq!(name_problem(good), None, "{good}");
        }
        for bad in ["1A", "A-B", "A B", "É", "A=B"] {
            assert_eq!(name_problem(bad), Some(NOT_A_NAME), "{bad}");
        }
        for path in ["PATH", "Path", "path"] {
            assert_eq!(name_problem(path), Some(PATH_REFUSED), "{path}");
        }
    }

    #[test]
    fn unit_only_good_named_variables_are_used() {
        let launch = AgentLaunch {
            env: vec![
                variable("GOOD", "1"),
                variable("", "blank"),
                variable("PATH", "x"),
                variable("9BAD", "2"),
            ],
            wrapper: None,
        };
        assert_eq!(launch.usable().collect::<Vec<_>>(), [("GOOD", "1")]);
    }

    #[test]
    fn unit_debug_names_variables_and_never_values() {
        let launch = AgentLaunch {
            env: vec![variable("API_KEY", "secret-value")],
            wrapper: None,
        };
        let shown = format!("{launch:?}");
        assert!(shown.contains("API_KEY"), "{shown}");
        assert!(!shown.contains("secret-value"), "{shown}");
    }

    #[test]
    fn unit_too_many_or_too_long_is_not_valid() {
        let many = AgentLaunch {
            env: vec![variable("A", "1"); super::MAX_LAUNCH_VARIABLES + 1],
            wrapper: None,
        };
        assert!(!many.is_valid());
        let long = AgentLaunch {
            env: vec![variable("A", &"x".repeat(super::MAX_LAUNCH_TEXT + 1))],
            wrapper: None,
        };
        assert!(!long.is_valid());
        let nul = AgentLaunch {
            env: vec![variable("A", "a\0b")],
            wrapper: None,
        };
        assert!(!nul.is_valid());
        assert!(AgentLaunch::default().is_valid());
    }
}

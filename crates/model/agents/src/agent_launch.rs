/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.177126
+ Revised: 	2026/12/27 03:43:35.841987
*/

//! How one agent is started beyond its own command: the tool search path, the user's variables
//! (Settings › Agents › Launch) and a program it is run through. The log names the variables,
//! never their values.
//!
//! Doesn't own: which variables are usable (`orin-settings` `agent_launch.rs`) or finding the
//! adapter (`provider.rs`).

use crate::{Words, texts::accounts as texts};
use anyhow::Result;
use orin_process::launch;
use std::{
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
    process::Command,
};

/// The environment and wrapper an agent starts with.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Launch {
    /// The tool search path the agent's command is looked up on, set as its `PATH`.
    pub tool_path: Option<OsString>,
    /// Variables added to the agent's environment, by name and value.
    pub env: Vec<(String, String)>,
    /// A program run with the agent's command and arguments after it.
    pub wrapper: Option<PathBuf>,
}

impl Launch {
    /// A start on `path` with nothing else set.
    pub fn on_path(path: Option<&OsStr>) -> Self {
        Self {
            tool_path: path.map(OsStr::to_owned),
            ..Self::default()
        }
    }

    /// The command that runs `program` with `args`: through the wrapper when one is set, with the
    /// user's variables, and with `PATH` last so none of them replaces it. A variable the launcher
    /// sets itself (cmd.exe's own) is kept as the launcher set it.
    pub fn command(&self, program: &Path, args: &[OsString]) -> Result<Command> {
        let mut command = match &self.wrapper {
            Some(wrapper) => {
                let found = self.find_wrapper(wrapper)?;
                let mut wrapped = vec![program.as_os_str().to_owned()];
                wrapped.extend_from_slice(args);
                launch::command(&found, &wrapped)?
            }
            None => launch::command(program, args)?,
        };
        let taken: Vec<OsString> = command
            .get_envs()
            .map(|(name, _)| name.to_owned())
            .collect();
        let names: Vec<&str> = self.env.iter().map(|(name, _)| name.as_str()).collect();
        if !names.is_empty() {
            tracing::info!(target: "orin::agents", ?names, wrapper = self.wrapper.is_some(), "agent launch settings applied");
        }
        for (name, value) in &self.env {
            let refused = name.eq_ignore_ascii_case("PATH")
                || taken.iter().any(|set| set.eq_ignore_ascii_case(name));
            if !refused {
                command.env(name, value);
            }
        }
        if let Some(path) = &self.tool_path {
            command.env("PATH", path);
        }
        Ok(command)
    }

    /// The wrapper as it will run: a path as given, or a bare name looked up on the tool path.
    fn find_wrapper(&self, wrapper: &Path) -> Result<PathBuf> {
        let path = self.tool_path.clone().or_else(|| std::env::var_os("PATH"));
        launch::resolve(wrapper, path.as_deref()).ok_or_else(|| {
            let missing = wrapper.display().to_string();
            Words::new(move || texts::no_such_program(&missing)).into()
        })
    }
}

/// Names only: a value may be a secret.
impl std::fmt::Debug for Launch {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<&str> = self.env.iter().map(|(name, _)| name.as_str()).collect();
        formatter
            .debug_struct("Launch")
            .field("tool_path", &self.tool_path)
            .field("env", &names)
            .field("wrapper", &self.wrapper)
            .finish()
    }
}

#[cfg(test)]
#[path = "agent_launch_tests.rs"]
mod tests;

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:35:21.100281
+ Revised: 	2026/12/02 16:35:24.532334
*/

//! The agents Orin offers and how each one's ACP adapter is found and started.
//!
//! Doesn't own: whether an agent is signed in (`accounts.rs`) or a running session (`session.rs`).

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::Launch;
use orin_process::launch;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provider {
    Claude,
    Codex,
    Gemini,
}

/// Tells a program run in an engine's place, such as the test fixture, which engine it speaks for.
pub const STAND_IN_ENV: &str = "ORIN_ACP_STAND_IN";

/// Where a launch command finds the ACP adapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AdapterSource {
    /// The adapter is installed and starts at once.
    Installed,
    /// `npx` first downloads the adapter, which can take minutes.
    Download,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderStatus {
    pub available: bool,
    pub executable: Option<PathBuf>,
    pub error: Option<String>,
    /// The npm package `npx` fetches and runs, when the adapter itself isn't installed.
    pub package: Option<&'static str>,
}

impl Provider {
    pub const ALL: [Self; 3] = [Self::Claude, Self::Codex, Self::Gemini];

    /// `program` run in this engine's place as `start` says, told which engine it speaks for.
    pub fn stand_in_launched(self, program: &Path, start: &Launch) -> Result<Command> {
        let mut command = start.command(program, &[])?;
        command.env(STAND_IN_ENV, self.id());
        Ok(command)
    }

    /// `program` run in this engine's place, told which engine it speaks for.
    pub fn stand_in(self, program: &Path) -> Command {
        let mut command = Command::new(program);
        command.env(STAND_IN_ENV, self.id());
        command
    }

    pub fn program(self) -> &'static str {
        match self {
            Self::Claude => "claude-agent-acp",
            Self::Codex => "codex-acp",
            Self::Gemini => "gemini",
        }
    }

    /// The adapter's npm package, run with `npx` when the adapter isn't on `PATH`. The version
    /// range follows the adapter's current major release so new models arrive without an
    /// Orin update while breaking releases don't.
    pub fn package(self) -> &'static str {
        match self {
            Self::Claude => "@agentclientprotocol/claude-agent-acp@0",
            Self::Codex => "@agentclientprotocol/codex-acp@2",
            Self::Gemini => "@google/gemini-cli@0",
        }
    }

    pub fn install_hint(self) -> &'static str {
        match self {
            Self::Claude => {
                "Install Node.js so Orin can fetch Claude's adapter, then sign in with Claude Code."
            }
            Self::Codex => {
                "Install Node.js so Orin can fetch Codex's adapter, then sign in with Codex."
            }
            Self::Gemini => {
                "Install Node.js so Orin can fetch Gemini CLI, then sign in with Gemini CLI."
            }
        }
    }

    /// The vendor's own installation guide for the agent's command-line tool.
    pub fn setup_url(self) -> &'static str {
        match self {
            Self::Claude => "https://code.claude.com/docs/en/setup",
            Self::Codex => "https://developers.openai.com/codex/cli/",
            Self::Gemini => "https://geminicli.com/docs/get-started/installation/",
        }
    }

    pub fn probe(self) -> ProviderStatus {
        self.probe_in(launch::tool_path(&[], launch::Discovery::Installations).as_deref())
    }

    /// Find the adapter on `path`, or else `npx` to fetch it on first use.
    pub fn probe_in(self, path: Option<&std::ffi::OsStr>) -> ProviderStatus {
        let status = self.resolve_status(path);
        tracing::debug!(
            provider = self.label(),
            available = status.available,
            via_npx = status.package.is_some(),
            "ACP adapter probed"
        );
        status
    }

    /// The adapter itself, else `npx` to fetch it, else an error naming what to install.
    fn resolve_status(self, path: Option<&std::ffi::OsStr>) -> ProviderStatus {
        if let Some(executable) = launch::resolve(Path::new(self.program()), path) {
            return available_status(executable, None);
        }
        if let Some(npx) = launch::resolve(Path::new("npx"), path) {
            return available_status(npx, Some(self.package()));
        }
        ProviderStatus {
            available: false,
            executable: None,
            error: Some(format!(
                "{} is not on PATH and Node.js (npx) isn't installed to fetch it. {}",
                self.program(),
                self.install_hint()
            )),
            package: None,
        }
    }

    /// The launch command, and whether it may first download the adapter.
    pub(super) fn command_in(self, start: &Launch) -> Result<(Command, AdapterSource)> {
        let status = self.probe_in(start.tool_path.as_deref());
        let executable = status
            .executable
            .context(status.error.unwrap_or_default())?;
        let args = self.arguments(status.package);
        let command = start.command(&executable, &args)?;
        let source = match status.package {
            Some(_) => AdapterSource::Download,
            None => AdapterSource::Installed,
        };
        Ok((command, source))
    }

    /// Arguments for the adapter itself, or for `npx` running `package`.
    pub fn arguments(self, package: Option<&str>) -> Vec<OsString> {
        let mut args: Vec<OsString> = Vec::new();
        if let Some(package) = package {
            args.extend(["-y".into(), package.into()]);
        }
        if self == Self::Gemini {
            args.push("--acp".into());
        }
        args
    }
}

fn available_status(executable: PathBuf, package: Option<&'static str>) -> ProviderStatus {
    ProviderStatus {
        available: true,
        executable: Some(executable),
        error: None,
        package,
    }
}

mod names;
#[cfg(test)]
mod tests;

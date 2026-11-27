// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:18:35.471132
//+ Revised: 	2026/11/25 20:09:03.112737
// -----------------------------------------------------------------------------

//! Starts the app under test on a made-up project in a scratch folder. The folder itself, and the
//! check that nothing in it names the user, are `privacy.rs`.

use anyhow::{Context, Result, ensure};
use std::{
    fs::{self, File},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

/// Names the Orin executable every rendered test starts, instead of the debug build `cargo test` builds.
pub const TEST_BINARY_ENV: &str = "ORIN_TEST_BINARY";

/// What a test changes about how Orin is started.
#[derive(Clone, Debug, Default)]
pub struct LaunchOptions {
    pub open_project: bool,
    pub agent_program: Option<PathBuf>,
    /// Extra environment, such as the updater's debug-build overrides.
    pub env: Vec<(String, String)>,
    /// Run this copy instead of the built binary (the updater replaces the file it runs from).
    pub executable: Option<PathBuf>,
}

pub fn launch(scratch: &Path, options: &LaunchOptions) -> Result<Child> {
    let fixture = create_fixture(scratch)?;
    let mut command = Command::new(executable(options));
    command
        .args(["--test-driver", "--settings"])
        .arg(scratch.join("settings.json"));
    if options.open_project {
        command.arg("--project").arg(fixture);
    }
    isolate(&mut command, scratch)?;
    if let Some(program) = &options.agent_program {
        command.env("ORIN_TEST_AGENT", program);
    }
    for (name, value) in &options.env {
        command.env(name, value);
    }
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    command.stderr(File::create(scratch.join("app.log"))?);
    command.creation_flags(0x0800_0000);
    command.spawn().context("launch native Orin test process")
}

/// The Orin to run: the test's own copy, else `ORIN_TEST_BINARY` (to run the rendered suite
/// against another build, such as the release binary the resource budgets
/// measure), else the debug build `cargo test` built.
fn executable(options: &LaunchOptions) -> PathBuf {
    options
        .executable
        .clone()
        .or_else(|| {
            std::env::var_os(TEST_BINARY_ENV)
                .map(|path| from_repository_root(Path::new(&path), &repository_root()))
        })
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_orin")))
}

/// The repository root: cargo runs a test from its own crate's folder, three levels below it.
fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// A relative `ORIN_TEST_BINARY` is read from the repository root, where the docs' commands run,
/// not from the test crate's folder that cargo starts the test in.
fn from_repository_root(path: &Path, root: &Path) -> PathBuf {
    if path.is_relative() {
        root.join(path)
    } else {
        path.to_path_buf()
    }
}

/// Keep the app's shell, agents, updater and log inside `scratch`, away from the real machine.
fn isolate(command: &mut Command, scratch: &Path) -> Result<()> {
    let system =
        PathBuf::from(std::env::var_os("SystemRoot").context("SystemRoot is required on Windows")?);
    command.env("ComSpec", system.join("System32/cmd.exe"));
    // The shell starts with the project; a fixed prompt keeps its temporary path out of captures.
    command.env("PROMPT", "$G");
    let agents = fake_codex(scratch)?;
    command.env("PATH", search_path(agents, &system)?);
    command.env_remove("ORIN_TEST_AGENT");
    command.env_remove("ORIN_ACP_FIXTURE_MODE");
    // The updater only sees what a test asks for, and never writes to the real cache.
    for name in ["ORIN_RELEASE_TARGET", "ORIN_UPDATE_SOURCES"] {
        command.env_remove(name);
    }
    command.env("ORIN_UPDATE_DIR", scratch.join("updates"));
    // The log file stays in the scratch folder too, where the privacy test reads it.
    command.env("ORIN_LOG_DIR", scratch.join("logs"));
    // Each shutdown step logs how long it took, so a quit that hangs names the step holding it.
    // A filter the runner set is kept.
    if std::env::var_os("ORIN_LOG").is_none() {
        command.env("ORIN_LOG", "orin=info,orin::exit=debug,warn");
    }
    // Nor is a real installation's registration read; a test that wants one names its own.
    command.env("ORIN_UPDATE_REGISTRATION", "Software\\Orin test none");
    Ok(())
}

/// A stand-in `codex` CLI: signed out, and its "login" only prints a marker, so the account
/// page and its sign-in flow never reach a real agent or account. Returns its folder.
fn fake_codex(scratch: &Path) -> Result<PathBuf> {
    let agents = scratch.join("agent-bin");
    fs::create_dir_all(&agents)?;
    fs::write(
        agents.join("codex.cmd"),
        concat!(
            "@echo off\r\n",
            "if \"%1 %2\"==\"login status\" (echo Not logged in & exit /b 1)\r\n",
            "if \"%1\"==\"login\" (echo FAKE CODEX LOGIN & exit /b 0)\r\n",
            "exit /b 2\r\n",
        ),
    )?;
    Ok(agents)
}

/// The app's `PATH`: the stand-in agents, Windows, and the folder holding Git, nothing else.
fn search_path(agents: PathBuf, system: &Path) -> Result<std::ffi::OsString> {
    let mut paths = vec![agents, system.join("System32"), system.to_path_buf()];
    if let Some(path) = std::env::var_os("PATH")
        && let Some(git) = std::env::split_paths(&path).find(|path| path.join("git.exe").is_file())
    {
        paths.push(git);
    }
    Ok(std::env::join_paths(paths)?)
}

pub fn create_fixture(scratch: &Path) -> Result<PathBuf> {
    let fixture = scratch.join("fixture");
    write_files(&fixture)?;
    for args in [
        vec!["init", "--initial-branch=main", "--quiet"],
        vec!["add", "."],
    ] {
        let status = Command::new("git")
            .current_dir(&fixture)
            // Whatever this computer's Git does with line endings, quietly.
            .args(["-c", "core.autocrlf=false"])
            .args(args)
            .status()?;
        ensure!(status.success(), "create fixture Git index failed");
    }
    // Changed after staging, so the file has both a staged and an unstaged diff.
    fs::write(
        fixture.join("src/main.rs"),
        "fn main() {\n    println!(\"after\");\n}\n",
    )?;
    Ok(fixture)
}

/// The fixture project's files as they are staged.
fn write_files(fixture: &Path) -> Result<()> {
    fs::create_dir_all(fixture.join("src"))?;
    fs::write(
        fixture.join("README.md"),
        concat!(
            "# Fixture\n",
            "A native Orin UI test project with **bold**, *soft*, and `inline code`.\n\n",
            "## Checklist\n\n",
            "- [x] Render headings\n",
            "- [ ] Follow [links](src/main.rs)\n\n",
            "> Supervise, don't babysit.\n\n",
            "| Column | Purpose |\n| --- | --- |\n| Code | Read and edit |\n\n",
            "```rust\nfn main() {}\n```\n",
        ),
    )?;
    fs::write(
        fixture.join("src/main.rs"),
        "fn main() {\n    println!(\"before\");\n}\n",
    )?;
    // Files of different kinds side by side (README, Config, Git, Code), a well-known tests
    // folder (Git skips empty folders, so it holds a file), and ignored build output.
    fs::write(
        fixture.join("Cargo.toml"),
        "[package]\nname = \"fixture\"\n",
    )?;
    fs::write(fixture.join(".gitignore"), "target/\n")?;
    fs::create_dir_all(fixture.join("tests"))?;
    fs::write(fixture.join("tests/smoke.rs"), "#[test]\nfn smoke() {}\n")?;
    fs::create_dir_all(fixture.join("target/debug"))?;
    fs::write(
        fixture.join("target/debug/app.bin"),
        [0x7f, b'E', b'L', b'F'],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{from_repository_root, repository_root};
    use std::path::Path;

    #[test]
    fn unit_relative_test_binary_is_read_from_the_repository_root() {
        let root = Path::new("C:/repo");
        assert_eq!(
            from_repository_root(Path::new("target/release/orin.exe"), root),
            root.join("target/release/orin.exe")
        );
        let absolute = Path::new("D:/builds/orin.exe");
        assert_eq!(from_repository_root(absolute, root), absolute);
    }

    #[test]
    fn unit_repository_root_holds_the_workspace_manifest() {
        assert!(repository_root().join("Cargo.lock").is_file());
    }
}

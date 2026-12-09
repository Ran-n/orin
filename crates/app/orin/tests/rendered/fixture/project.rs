/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 21:26:02.412713
+ Revised: 	2026/12/09 22:02:16.216855
*/

//! The made-up project every rendered test opens: a few files of different kinds, staged in Git
//! and then changed, so the app has a staged and an unstaged diff to show.

use anyhow::{Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub fn create_fixture(scratch: &Path) -> Result<PathBuf> {
    let fixture = scratch.join("fixture");
    write_files(&fixture)?;
    // A test that starts Orin again in the same scratch folder finds the repository made already.
    let init =
        (!fixture.join(".git").exists()).then(|| vec!["init", "--initial-branch=main", "--quiet"]);
    for args in init.into_iter().chain([vec!["add", "."]]) {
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

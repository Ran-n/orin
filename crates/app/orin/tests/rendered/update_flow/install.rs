/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:50.573536
+ Revised: 	2026/12/24 16:25:45.649475
*/

//! Installing an update: the swap, the restart, and what Windows shows afterwards.

use super::*;

/// A scratch folder holding a copy of Orin, so installing replaces the copy, not the build.
pub(super) fn scratch_with_copy() -> Result<(tempfile::TempDir, PathBuf)> {
    // A name no other run uses, so `expect_restart` can't mistake another test's Orin for ours.
    static COPIES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let scratch = super::super::privacy::scratch()?;
    let copy = scratch.path().join(format!(
        "orin-under-test-{}-{}{}",
        std::process::id(),
        COPIES.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        std::env::consts::EXE_SUFFIX
    ));
    fs::copy(env!("CARGO_BIN_EXE_orin"), &copy)?;
    Ok((scratch, copy))
}

/// The "new" Orin: the same program with a marker appended (the system ignores trailing bytes),
/// so the replaced file can be told from the old one.
pub(super) fn new_binary() -> Result<Vec<u8>> {
    let mut binary = downloadable()?;
    binary.extend_from_slice(b"ORIN-UPDATE-TEST-MARKER");
    Ok(binary)
}

#[cfg(not(target_os = "linux"))]
fn downloadable() -> Result<Vec<u8>> {
    Ok(fs::read(env!("CARGO_BIN_EXE_orin"))?)
}

/// The program without its debug information. A Linux test build carries it inside the program,
/// which makes it larger than the largest download Orin accepts; a release has none.
#[cfg(target_os = "linux")]
fn downloadable() -> Result<Vec<u8>> {
    let scratch = tempfile::tempdir()?;
    let stripped = scratch.path().join("orin");
    let status = std::process::Command::new("strip")
        .args(["--strip-debug", "-o"])
        .arg(&stripped)
        .arg(env!("CARGO_BIN_EXE_orin"))
        .status()
        .context("strip, from binutils, is needed to make a download")?;
    ensure!(status.success(), "strip failed: {status}");
    Ok(fs::read(&stripped)?)
}

pub(super) fn installed_marker(copy: &Path) -> Result<bool> {
    let bytes = fs::read(copy)?;
    Ok(bytes.ends_with(b"ORIN-UPDATE-TEST-MARKER"))
}

/// The partial downloads left in the scratch updates folder. No folder is none left; one that
/// can't be read is an error, not a pass.
pub(super) fn leftover_downloads(scratch: &Path) -> Result<usize> {
    let entries = match fs::read_dir(scratch.join("updates")) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error).context("the updates folder could not be read"),
    };
    let mut left = 0;
    for entry in entries {
        let name = entry
            .context("the updates folder could not be listed")?
            .file_name();
        left += usize::from(name.to_string_lossy().starts_with("orin-update-"));
    }
    Ok(left)
}

/// Update and restart: download, verify, replace the copy, and reopen the same project.
pub fn install_restarts_into_same_project() -> Result<()> {
    let server = release_server(new_binary()?);
    let (scratch, copy) = scratch_with_copy()?;
    let mut options = release_options(&server)?;
    options.executable = Some(copy.clone());
    let mut app = AppDriver::start_in(scratch, options)?;
    let scratch = app.scratch().to_path_buf();
    open_updates(&mut app)?;
    app.click("update-check-now")?;
    app.wait_for("offered update", |state| state["update"]["banner"] == true)?;
    let old = app.child_id();
    app.click("update-install")?;
    let status = app.wait_exit(Duration::from_secs(60))?;
    ensure!(
        status.success(),
        "the old Orin closed cleanly: {}",
        app.logs()
    );
    ensure!(
        installed_marker(&copy)?,
        "the copy on disk is the new binary"
    );
    ensure!(
        leftover_downloads(&scratch)? == 0,
        "the download was moved into place"
    );
    expect_restart(&scratch, &copy, old)
}

/// An installed Orin that updates itself: Windows shows the version first installed until the
/// new version starts, and the new version corrects it. The registration is made stale only
/// once the old Orin is running, so nothing but the restarted one can have corrected it.
#[cfg(windows)]
pub fn installed_copy_shows_its_new_version() -> Result<()> {
    let server = release_server(new_binary()?);
    let (scratch, copy) = scratch_with_copy()?;
    let folder = copy.parent().context("the copy is in a folder")?;
    let installed = Installed::new("rendered", folder);
    let mut options = release_options(&server)?;
    options.executable = Some(copy.clone());
    options
        .env
        .push(("ORIN_UPDATE_REGISTRATION".into(), installed.key.clone()));
    let mut app = AppDriver::start_in(scratch, options)?;
    let scratch = app.scratch().to_path_buf();
    open_updates(&mut app)?;
    // The old Orin corrects the registration too when it starts: wait for that, by the name
    // (the fixture's version may already be the running one), before making it stale.
    wait_for_value(&installed, "DisplayName", "Orin")
        .context("the running Orin registers itself")?;
    installed.set("DisplayVersion", "REG_SZ", "0.0.1");
    installed.set("DisplayName", "REG_SZ", "Orin version 0.0.1");
    app.click("update-check-now")?;
    app.wait_for("offered update", |state| state["update"]["banner"] == true)?;
    let old = app.child_id();
    app.click("update-install")?;
    let status = app.wait_exit(Duration::from_secs(60))?;
    ensure!(
        status.success(),
        "the old Orin closed cleanly: {}",
        app.logs()
    );
    // The new Orin is started before the old one is gone, so it may already have corrected it.
    expect_restart(&scratch, &copy, old)?;
    wait_for_value(&installed, "DisplayVersion", env!("CARGO_PKG_VERSION"))
        .context("the restarted Orin corrects the version")?;
    ensure!(
        installed.value("DisplayName") == "Orin",
        "the name no longer carries a version"
    );
    Ok(())
}

#[cfg(windows)]
pub(super) fn wait_for_value(installed: &Installed, name: &str, expected: &str) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let shown = installed.value(name);
        if shown == expected {
            return Ok(());
        }
        if Instant::now() > deadline {
            bail!("{name} is {shown}, not {expected}");
        }
        thread::sleep(Duration::from_millis(100));
    }
}

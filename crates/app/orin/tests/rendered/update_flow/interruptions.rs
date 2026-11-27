// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:50.637660
//+ Revised: 	2026/11/26 10:09:43.383528
// -----------------------------------------------------------------------------

//! What holds or stops an update: unsaved edits, quitting, cancelling.

use super::*;

/// Unsaved edits stop the restart; the update is installed and Discard & close relaunches.
pub fn unsaved_edits_hold_the_restart() -> Result<()> {
    let server = release_server(new_binary()?);
    let (scratch, copy) = scratch_with_copy()?;
    let mut options = release_options(&server)?;
    options.executable = Some(copy.clone());
    let mut app = AppDriver::start_in(scratch, options)?;
    let scratch = app.scratch().to_path_buf();
    app.click("file:README.md")?;
    app.wait_for("README open", |state| state["editor_text"].is_string())?;
    app.click("editor-input")?;
    app.window.type_text("unsaved")?;
    app.wait_for("dirty editor", |state| state["editor_dirty"] == true)?;
    open_updates(&mut app)?;
    app.click("update-check-now")?;
    app.wait_for("offered update", |state| state["update"]["banner"] == true)?;
    app.click("update-install")?;
    let next = next_version();
    let state = app.wait_for("installed, waiting for the edits", |state| {
        state["update"]["installed"] == next.as_str()
            && state["error"]
                .as_str()
                .is_some_and(|error| error.contains("unsaved edits"))
            // Controls are measured when drawn, so wait for the frame that shows the banner.
            && control_enabled(state, "update-restart").is_some()
    })?;
    ensure!(installed_marker(&copy)?, "the update is already in place");
    for id in ["update-restart", "discard-close"] {
        ensure!(
            control_enabled(&state, id) == Some(true),
            "{id} is offered: {:?}, error {}",
            control_enabled(&state, id),
            state["error"]
        );
    }
    let capture = app.capture_settled()?;
    pixels::assert_visible_controls(&capture, &state)?;
    let old = app.child_id();
    app.click("discard-close")?;
    let status = app.wait_exit(Duration::from_secs(30))?;
    ensure!(status.success(), "closed cleanly: {}", app.logs());
    expect_restart(&scratch, &copy, old)
}

/// Quitting in the middle of a download cancels it and leaves no file behind.
pub fn quit_mid_download_leaves_nothing() -> Result<()> {
    let binary = new_binary()?;
    let server = release_server(binary.clone());
    server.route("/asset", Reply::ok(binary).paced(Duration::from_millis(40)));
    let (scratch, copy) = scratch_with_copy()?;
    let mut options = release_options(&server)?;
    options.executable = Some(copy.clone());
    let mut app = AppDriver::start_in(scratch, options)?;
    open_updates(&mut app)?;
    app.click("update-check-now")?;
    app.wait_for("offered update", |state| state["update"]["banner"] == true)?;
    app.click("update-install")?;
    let state = app.wait_for("downloading", |state| {
        state["update"]["downloading"]
            .as_u64()
            .is_some_and(|read| read > 0)
    })?;
    ensure!(
        control_enabled(&state, "update-cancel") == Some(true),
        "Cancel is offered while downloading"
    );
    let scratch = app.scratch().to_path_buf();
    app.shutdown()?;
    let deadline = Instant::now() + Duration::from_secs(5);
    while leftover_downloads(&scratch)? > 0 && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(100));
    }
    ensure!(
        leftover_downloads(&scratch)? == 0,
        "the partial download was deleted"
    );
    ensure!(!installed_marker(&copy)?, "nothing was installed");
    Ok(())
}

/// Cancel stops the download, deletes its file, and offers the release again.
pub fn cancel_mid_download_leaves_nothing() -> Result<()> {
    let binary = new_binary()?;
    let server = release_server(binary.clone());
    server.route("/asset", Reply::ok(binary).paced(Duration::from_millis(40)));
    let (scratch, copy) = scratch_with_copy()?;
    let mut options = release_options(&server)?;
    options.executable = Some(copy.clone());
    let mut app = AppDriver::start_in(scratch, options)?;
    let scratch = app.scratch().to_path_buf();
    open_updates(&mut app)?;
    app.click("update-check-now")?;
    app.wait_for("offered update", |state| state["update"]["banner"] == true)?;
    app.click("update-install")?;
    app.wait_for("downloading", |state| {
        state["update"]["downloading"]
            .as_u64()
            .is_some_and(|read| read > 0)
    })?;
    app.click("update-cancel")?;
    let state = app.wait_for("download cancelled", |state| {
        state["update"]["downloading"].is_null()
            && control_enabled(state, "update-install") == Some(true)
    })?;
    ensure!(
        state["error"].is_null(),
        "a cancel is not an error: {}",
        state["error"]
    );
    let capture = app.capture_settled()?;
    pixels::assert_visible_controls(&capture, &state)?;
    let deadline = Instant::now() + Duration::from_secs(5);
    while leftover_downloads(&scratch)? > 0 && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(100));
    }
    ensure!(
        leftover_downloads(&scratch)? == 0,
        "the partial download was deleted"
    );
    ensure!(!installed_marker(&copy)?, "nothing was installed");
    app.shutdown()
}

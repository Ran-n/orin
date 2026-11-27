// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:50.806076
//+ Revised: 	2026/11/26 10:09:43.444069
// -----------------------------------------------------------------------------

//! Downloads that must be refused: a stranger's signature, a wrong checksum.

use super::*;

/// A release signed by someone other than the maintainer is refused before its binary is even
/// fetched, however well its checksum matches.
pub fn wrong_signature_is_refused() -> Result<()> {
    let binary = new_binary()?;
    let server = release_server(binary.clone());
    server.route(
        "/asset.minisig",
        Reply::ok(sig_text(STRANGER_SECRET, &binary)),
    );
    let (scratch, copy) = scratch_with_copy()?;
    let mut options = release_options(&server)?;
    options.executable = Some(copy.clone());
    let mut app = AppDriver::start_in(scratch, options)?;
    open_updates(&mut app)?;
    app.click("update-check-now")?;
    app.wait_for("offered update", |state| state["update"]["banner"] == true)?;
    app.click("update-install")?;
    let next = next_version();
    let state = app.wait_for("signature error", |state| {
        state["error"].as_str().is_some_and(|error| {
            error
                == format!(
                    "The download of Orin {next} isn't signed with Orin's release key, so it wasn't installed."
                )
        })
    })?;
    ensure!(
        state["update"]["installed"].is_null(),
        "nothing was installed"
    );
    ensure!(!installed_marker(&copy)?, "the binary is untouched");
    ensure!(
        server.requests("/asset") == 0,
        "the unsigned binary was downloaded"
    );
    ensure!(
        leftover_downloads(app.scratch())? == 0,
        "nothing was left in the download folder"
    );
    let capture = app.capture_settled()?;
    pixels::assert_visible_controls(&capture, &state)?;
    app.shutdown()
}

/// A binary that doesn't match its signed checksum leaves the installed one alone and says why.
pub fn wrong_checksum_is_refused() -> Result<()> {
    let server = release_server(new_binary()?);
    // The checksum and signature are the release's own; the bytes served are not.
    server.route("/asset", Reply::ok(b"something else".to_vec()));
    let (scratch, copy) = scratch_with_copy()?;
    let mut options = release_options(&server)?;
    options.executable = Some(copy.clone());
    let mut app = AppDriver::start_in(scratch, options)?;
    open_updates(&mut app)?;
    app.click("update-check-now")?;
    app.wait_for("offered update", |state| state["update"]["banner"] == true)?;
    app.click("update-install")?;
    let next = next_version();
    let state = app.wait_for("checksum error", |state| {
        state["error"].as_str().is_some_and(|error| {
            error
                == format!(
                    "The download of Orin {next} didn't match its checksum, so it wasn't installed."
                )
        })
    })?;
    ensure!(
        state["update"]["installed"].is_null(),
        "nothing was installed"
    );
    ensure!(!installed_marker(&copy)?, "the binary is untouched");
    ensure!(
        leftover_downloads(app.scratch())? == 0,
        "the bad download was deleted"
    );
    let capture = app.capture_settled()?;
    pixels::assert_visible_controls(&capture, &state)?;
    app.shutdown()
}

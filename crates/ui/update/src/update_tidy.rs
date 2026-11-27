// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/15 19:26:21.886479
//+ Revised: 	2026/11/25 19:51:09.048591
// -----------------------------------------------------------------------------

//! What a start tidies up after an update, on a thread of its own. Which files are leftovers and what
//! the installed records should say is `orin_update`'s.

use orin_update::install::running_executable;
use std::path::Path;

/// What a start tidies up after an update, off the startup path: downloads and swap files a crashed
/// run left behind, the version Windows shows for an installed Orin, and the version in a macOS `Orin.app`.
pub fn tidy_after_updates() {
    let spawned = std::thread::Builder::new()
        .name("orin-update-tidy".into())
        .spawn(|| {
            clean_update_leftovers();
            tidy_around_executable();
        });
    if let Err(error) = spawned {
        tracing::warn!(target: "orin::update", %error, "Update tidy-up thread could not start");
    }
}

fn clean_update_leftovers() {
    let Some(dir) = orin_update::install::download_dir() else {
        return;
    };
    match orin_update::install::clean_leftovers(&dir) {
        Ok(0) => {}
        Ok(removed) => {
            tracing::info!(target: "orin::update", removed, "Leftover update downloads deleted")
        }
        Err(error) => {
            tracing::warn!(target: "orin::update", %error, "Leftover update downloads could not be deleted")
        }
    }
}

/// What belongs to the file this Orin runs from, whichever link it was started through.
fn tidy_around_executable() {
    match running_executable() {
        Ok(executable) => {
            clean_replacement_leftovers(&executable);
            sync_installed_version(&executable);
            sync_bundle_version(&executable);
        }
        Err(error) => {
            tracing::warn!(target: "orin::update", %error, "Nothing beside the running binary was tidied up")
        }
    }
}

/// The backup an interrupted swap kept beside the executable, and what replacing left there.
fn clean_replacement_leftovers(executable: &Path) {
    match orin_update::install::clean_replacements(executable) {
        Ok(0) => {}
        Ok(removed) => {
            tracing::info!(target: "orin::update", removed, "Files of an interrupted update deleted")
        }
        Err(error) => {
            tracing::warn!(target: "orin::update", %error, "Files of an interrupted update could not be deleted")
        }
    }
}

/// An in-app update swaps the binary only, so the new version corrects what Settings › Apps shows.
fn sync_installed_version(executable: &Path) {
    use orin_update::registration::{Registration, key, sync};
    match sync(&key(), executable, &orin_update::target::current_version()) {
        Ok(Registration::Updated) => {
            tracing::info!(target: "orin::update", "Installed version shown by Windows updated")
        }
        Ok(Registration::Current | Registration::NotInstalled) => {}
        Err(error) => {
            tracing::warn!(target: "orin::update", %error, "Installed version shown by Windows could not be updated")
        }
    }
}

/// The same for macOS: the `Info.plist` of the `Orin.app` this binary runs from shows its version.
fn sync_bundle_version(executable: &Path) {
    use orin_update::{bundle::sync, registration::Registration};
    match sync(executable, &orin_update::target::current_version()) {
        Ok(Registration::Updated) => {
            tracing::info!(target: "orin::update", "Version in the Orin.app Info.plist updated")
        }
        Ok(Registration::Current | Registration::NotInstalled) => {}
        Err(error) => {
            tracing::warn!(target: "orin::update", %error, "Version in the Orin.app Info.plist could not be updated")
        }
    }
}

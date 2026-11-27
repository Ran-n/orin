// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 13:57:23.030424
//+ Revised: 	2026/11/26 06:19:33.958312
// -----------------------------------------------------------------------------

//! Tests of the download thread: what it answers when it can't go on.

use super::answered;
use orin_update::release::UpdateError;

#[test]
fn regression_a_panicking_download_answers_with_an_error() {
    let result = answered(|| panic!("hasher broke"));
    assert!(matches!(result, Err(UpdateError::Io(message)) if message.contains("stopped")));
}

#[cfg(feature = "test-support")]
mod folder {
    use super::super::DownloadJob;
    use orin_update::{
        cancel::Cancel,
        release::{Asset, UpdateError},
        source::{Http, Https, Timeouts},
        testing::release_server::{FixtureServer, Reply},
    };
    use semver::Version;
    use std::{path::Path, sync::Arc};

    fn asset(server: &FixtureServer, path: &str) -> Asset {
        Asset {
            name: path.trim_start_matches('/').into(),
            url: server.url(path),
        }
    }

    fn job(server: &FixtureServer, dir: &Path) -> DownloadJob {
        let (sender, _receiver) = crate::events::channel();
        DownloadJob {
            version: Version::new(9, 0, 0),
            asset: asset(server, "/asset"),
            checksum: asset(server, "/asset.b3"),
            signature: asset(server, "/asset.minisig"),
            dir: dir.to_owned(),
            cancel: Arc::new(Cancel::default()),
            sender,
        }
    }

    /// Asserts that an Orin at `executable` refuses the update without downloading anything.
    fn assert_refused_before_downloading(executable: &Path, downloads: &Path) {
        let server = FixtureServer::start(vec![("/asset", Reply::ok("a new Orin"))]);
        let http = Http::new(Timeouts::default(), Https::Optional);
        let refused = job(&server, downloads).install_over(executable, &http);
        assert!(
            matches!(refused, Err(UpdateError::Replace { .. })),
            "{refused:?}"
        );
        assert_eq!(server.requests("/asset"), 0);
        assert_eq!(server.total_requests(), 0);
    }

    #[test]
    fn regression_a_folder_that_takes_no_new_file_refuses_before_the_download() {
        // The whole release was downloaded before it turned out that it couldn't be put in place.
        let folder = tempfile::tempdir().unwrap();
        let executable = folder.path().join("no-such-folder").join("orin");
        assert_refused_before_downloading(&executable, folder.path());
    }

    /// A folder made read-only, made writable again however the test ends, so it can be removed.
    #[cfg(unix)]
    struct ReadOnly<'a>(&'a std::path::Path);

    #[cfg(unix)]
    impl Drop for ReadOnly<'_> {
        fn drop(&mut self) {
            use std::os::unix::fs::PermissionsExt;
            let writable = std::fs::Permissions::from_mode(0o755);
            if let Err(error) = std::fs::set_permissions(self.0, writable) {
                // A panic here, while a failed assertion unwinds, would abort the whole run.
                eprintln!("the folder could not be made writable again: {error}");
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn regression_a_read_only_folder_refuses_before_the_download() {
        // A mounted disk image, or a folder of another user.
        use std::{
            fs::{self, Permissions},
            os::unix::fs::PermissionsExt,
            process::Command,
        };
        let answer = Command::new("id").arg("-u").output().unwrap();
        if String::from_utf8_lossy(&answer.stdout).trim() == "0" {
            // Root may write into any folder, so nothing is refused.
            return;
        }
        let folder = tempfile::tempdir().unwrap();
        let installed = folder.path().join("installed");
        fs::create_dir(&installed).unwrap();
        fs::write(installed.join("orin"), "running").unwrap();
        fs::set_permissions(&installed, Permissions::from_mode(0o555)).unwrap();
        let _writable_again = ReadOnly(&installed);
        assert_refused_before_downloading(&installed.join("orin"), folder.path());
    }
}

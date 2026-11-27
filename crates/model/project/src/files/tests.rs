// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:47.434348
//+ Revised: 	2026/11/25 19:50:54.019335
// -----------------------------------------------------------------------------

//! Which entries a listing leaves out.

use super::{ProjectError, vanished};

#[test]
fn regression_only_a_deleted_entry_is_skipped_while_listing() {
    let io = |kind| ProjectError::Io {
        path: "target/tmp".into(),
        source: std::io::Error::from(kind),
    };
    assert!(vanished(&io(std::io::ErrorKind::NotFound)));
    assert!(!vanished(&io(std::io::ErrorKind::PermissionDenied)));
    assert!(!vanished(&ProjectError::OutsideRoot));
    assert!(!vanished(&ProjectError::InvalidPath));
}

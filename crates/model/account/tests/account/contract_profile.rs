// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:35.406158
//+ Revised: 	2026/11/30 03:59:35.406158
// -----------------------------------------------------------------------------

//! The profile's golden files: the display name, the picture's upload (and one of the wrong
//! size), fetching it and its 304, a missing one, and removing it. `picture-show` and
//! `picture-not-modified` are Orin's own, written from the service's API reference, which has no
//! golden file for a picture's answer yet.

use super::replay::{Replay, TOKEN, golden, png};
use orin_account::{AccountError, Code, Secret, client::Fetched};

fn token() -> Secret {
    Secret::new(TOKEN)
}

#[test]
fn contract_rename() {
    let file = golden("account-rename");
    let replay = Replay::of(&file);
    let name = file["request"]["body"]["display_name"].as_str();
    let account = replay.client().rename(&token(), name).unwrap();
    replay.assert_sent(&file);
    assert_eq!(account.display_name.as_deref(), Some("Ran Hash"));
}

#[test]
fn contract_upload_a_picture_and_one_of_the_wrong_size() {
    let file = golden("picture-upload");
    let replay = Replay::of(&file);
    let account = replay
        .client()
        .upload_picture(&token(), &png(256, 256))
        .unwrap();
    replay.assert_sent(&file);
    assert_eq!(account.picture_revision, Some(7));
    let file = golden("picture-upload-wrong-size");
    let replay = Replay::of(&file);
    let refused = replay
        .client()
        .upload_picture(&token(), &png(255, 256))
        .unwrap_err();
    replay.assert_sent(&file);
    assert_eq!(refused, AccountError::Service(Code::WrongSize));
}

#[test]
fn contract_fetch_the_picture_and_its_304() {
    let file = golden("picture-show");
    let replay = Replay::of(&file);
    let fetched = replay.client().picture(&token(), None).unwrap();
    replay.assert_sent(&file);
    let Fetched::Picture { revision, png } = fetched else {
        panic!("a picture came: {fetched:?}");
    };
    assert_eq!(revision, 7, "the revision is the ETag's");
    assert!(png.starts_with(b"\x89PNG"));
    let file = golden("picture-not-modified");
    let replay = Replay::of(&file);
    let fetched = replay.client().picture(&token(), Some(7)).unwrap();
    replay.assert_sent(&file);
    assert_eq!(fetched, Fetched::NotModified);
}

#[test]
fn contract_a_missing_picture_and_removing_one() {
    let file = golden("picture-missing");
    let replay = Replay::of(&file);
    let missing = replay.client().picture(&token(), None).unwrap_err();
    replay.assert_sent(&file);
    assert_eq!(missing, AccountError::Service(Code::NoPicture));
    let file = golden("picture-delete");
    let replay = Replay::of(&file);
    replay.client().delete_picture(&token()).unwrap();
    replay.assert_sent(&file);
}

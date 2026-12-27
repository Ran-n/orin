/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:17.319225
+ Revised: 	2026/12/27 03:53:53.585150
*/

//! The workers and folders the picture tests start from: a signed-in worker with its cache folder,
//! a worker with none, and the folders that can't be used as one.

use super::{PASSWORD, credentials, replay::png};
use orin_account::{
    AccountClient, Job, PictureCache, ProfileJob, Worker, picture, testing::FakeService,
};
use orin_credentials::{CredentialStore, memory::MemoryStore};
use std::{path::Path, path::PathBuf, sync::Arc};

pub const GET_PICTURE: &str = "GET /v1/account/picture";
pub const DELETE_PICTURE: &str = "DELETE /v1/account/picture";

pub fn picture_bytes() -> Arc<[u8]> {
    picture::prepare(&png(400, 300)).unwrap().into()
}

/// A worker that is not signed in, keeping its picture in `folder` when it has one.
pub fn plain(service: &FakeService, folder: Option<&Path>) -> Worker {
    let store: Arc<dyn CredentialStore> = Arc::new(MemoryStore::default());
    let cache = folder.map(PictureCache::new);
    Worker::new(AccountClient::patient(&service.endpoint()), store).with_cache(cache)
}

/// Sign `worker` in to the account `orin_user`, which must exist.
pub fn sign_in(worker: &mut Worker) {
    worker.run(Job::SignIn(credentials("orin_user", PASSWORD)), &|| false);
}

/// A worker signed in to a new account on `service`, keeping its picture in `folder`.
pub fn signed_in(service: &FakeService, folder: &Path) -> Worker {
    service.add_account("orin_user", PASSWORD);
    let mut worker = plain(service, Some(folder));
    sign_in(&mut worker);
    worker
}

/// A regular file where a folder should be: nothing can be kept there or read from there.
pub fn file_as_folder(root: &Path) -> PathBuf {
    let file = root.join("not-a-folder");
    std::fs::write(&file, b"a file, not a folder").unwrap();
    file
}

/// A folder holding a directory named like a kept picture: it can't be read, written over or
/// removed as a picture is.
pub fn stuck_folder(root: &Path, revision: u64) -> PathBuf {
    let folder = root.join("stuck");
    std::fs::create_dir_all(folder.join(format!("picture-{revision}.png"))).unwrap();
    folder
}

/// A picture on the service, uploaded by a worker with no cache, and a signed-in worker with an
/// empty cache folder under `root` to fetch it with.
pub fn fetch_setup(service: &FakeService, root: &Path) -> (u64, Worker) {
    service.add_account("orin_user", PASSWORD);
    let mut sender = plain(service, None);
    sign_in(&mut sender);
    sender.run_profile(ProfileJob::Upload(picture_bytes()));
    let revision = service.picture("orin_user").unwrap().0;
    let mut worker = plain(service, Some(&root.join("empty")));
    sign_in(&mut worker);
    (revision, worker)
}

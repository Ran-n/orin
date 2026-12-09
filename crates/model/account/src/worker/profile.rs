// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:52:42.655252
//+ Revised: 	2026/11/30 03:59:39.113331
// -----------------------------------------------------------------------------

//! The profile's requests: the picture from the cache or the service, a chosen file made into the
//! PNG the service takes, the upload, removing it and the display name. The cache follows each
//! answer: an uploaded or fetched picture is kept, a removed one deleted.

use super::Worker;
use crate::{
    client::Fetched,
    error::{AccountError, Code},
    picture::{self, PictureCache, PictureError, read_png},
    profile::{CacheState, Picture, ProfileAnswer, ProfileJob, ProfileOutcome},
    secret::Secret,
};
use std::{fs, io::Read, path::Path};

impl Worker {
    /// Run the profile request `job`.
    pub fn run_profile(&mut self, job: ProfileJob) -> ProfileOutcome {
        let call = job.call();
        let mut cache = CacheState::Fine;
        let answer = match job {
            ProfileJob::Cached(revision) => {
                ProfileAnswer::Picture(self.cached(revision, &mut cache))
            }
            ProfileJob::Prepare(path) => ProfileAnswer::Prepared(prepare_file(&path)),
            other => self.profile_with_token(other, &mut cache),
        };
        log_profile(call.key(), &answer, cache);
        ProfileOutcome {
            call,
            answer,
            cache,
        }
    }

    /// The requests that need the saved sign-in; a refused token signs this computer out.
    fn profile_with_token(&mut self, job: ProfileJob, cache: &mut CacheState) -> ProfileAnswer {
        let Some(token) = self.token() else {
            self.forget_picture();
            return ProfileAnswer::NoToken;
        };
        let answer = match job {
            ProfileJob::Fetch { revision, shown } => self.fetch(&token, (revision, shown), cache),
            ProfileJob::Upload(png) => self.upload(&token, &png, cache),
            ProfileJob::Remove => self.remove(&token, cache),
            ProfileJob::Rename(name) => match self.client.rename(&token, name.as_deref()) {
                Ok(account) => ProfileAnswer::Saved(account),
                Err(error) => ProfileAnswer::Failed(error),
            },
            ProfileJob::Cached(_) | ProfileJob::Prepare(_) => ProfileAnswer::NoToken,
        };
        if matches!(&answer, ProfileAnswer::Failed(error) if error.signed_out()) {
            self.forget();
        }
        answer
    }

    /// The picture of `revision` from the cache; a folder that can't be read counts as empty.
    fn cached(&self, revision: u64, cache: &mut CacheState) -> Option<Picture> {
        let loaded = self.cache.as_ref()?.load(revision);
        match loaded {
            Ok(found) => found.map(|(png, image)| Picture::new(Some(revision), png, image)),
            Err(error) => {
                tracing::warn!(target: "orin::account", %error, "The cached picture couldn't be read");
                *cache = CacheState::Failed;
                None
            }
        }
    }

    fn fetch(
        &self,
        token: &Secret,
        (revision, shown): (Option<u64>, Option<u64>),
        cache: &mut CacheState,
    ) -> ProfileAnswer {
        let Some(revision) = revision else {
            self.forget_picture();
            return ProfileAnswer::Picture(None);
        };
        if let Some(picture) = self.cached(revision, cache) {
            return ProfileAnswer::Picture(Some(picture));
        }
        match self.client.picture(token, shown) {
            Ok(Fetched::NotModified) => ProfileAnswer::Unchanged,
            Ok(Fetched::Picture { revision, png }) => match read_png(&png) {
                Ok(image) => {
                    self.keep_picture(revision, &png, cache);
                    ProfileAnswer::Picture(Some(Picture::new(Some(revision), png, image)))
                }
                Err(_) => ProfileAnswer::Failed(AccountError::Unreadable),
            },
            Err(AccountError::Service(Code::NoPicture)) => {
                self.forget_picture();
                ProfileAnswer::Picture(None)
            }
            Err(error) => ProfileAnswer::Failed(error),
        }
    }

    fn upload(&self, token: &Secret, png: &[u8], cache: &mut CacheState) -> ProfileAnswer {
        match self.client.upload_picture(token, png) {
            Ok(account) => {
                if let Some(revision) = account.picture_revision {
                    self.keep_picture(revision, png, cache);
                }
                ProfileAnswer::Saved(account)
            }
            Err(error) => ProfileAnswer::Failed(error),
        }
    }

    /// Remove the picture; one already gone is removed too.
    fn remove(&self, token: &Secret, cache: &mut CacheState) -> ProfileAnswer {
        match self.client.delete_picture(token) {
            Ok(()) | Err(AccountError::Service(Code::NoPicture)) => {
                if let Some(Err(error)) = self.cache.as_ref().map(PictureCache::clear) {
                    tracing::warn!(target: "orin::account", %error, "The cached picture couldn't be deleted");
                    *cache = CacheState::Failed;
                }
                ProfileAnswer::Removed
            }
            Err(error) => ProfileAnswer::Failed(error),
        }
    }

    /// Keep `png` as the picture of `revision`; a failure is logged and said once.
    fn keep_picture(&self, revision: u64, png: &[u8], cache: &mut CacheState) {
        let Some(folder) = &self.cache else {
            return;
        };
        if let Err(error) = folder.keep(revision, png) {
            tracing::warn!(target: "orin::account", %error, "The picture couldn't be cached");
            *cache = CacheState::Failed;
        }
    }
}

/// Read the chosen file, refusing one over the limit before reading it, and prepare it.
fn prepare_file(path: &Path) -> Result<Picture, PictureError> {
    let file = fs::File::open(path).map_err(|_| PictureError::Unreadable)?;
    let size = file.metadata().map_err(|_| PictureError::Unreadable)?.len();
    if size > picture::MAX_FILE {
        return Err(PictureError::FileTooLarge);
    }
    let mut bytes = Vec::new();
    file.take(picture::MAX_FILE + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| PictureError::Unreadable)?;
    let png = picture::prepare(&bytes)?;
    let image = read_png(&png)?;
    Ok(Picture::new(None, png, image))
}

/// One line per profile request: what it was and what came of it, never a name or a picture.
fn log_profile(call: &'static str, answer: &ProfileAnswer, cache: CacheState) {
    let cached = cache == CacheState::Fine;
    match answer {
        ProfileAnswer::Failed(error) => {
            tracing::warn!(target: "orin::account", call, code = error.code(), "Profile request failed");
        }
        ProfileAnswer::Prepared(Err(error)) => {
            tracing::warn!(target: "orin::account", call, code = error.code(), "The chosen picture can't be used");
        }
        _ => tracing::info!(target: "orin::account", call, cached, "Profile request done"),
    }
}

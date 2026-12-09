// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:52:41.943684
//+ Revised: 	2026/11/30 03:59:38.037090
// -----------------------------------------------------------------------------

//! The picture kept on this computer, by revision, as `picture-<revision>.png` in the cache
//! folder's `account` folder, so the next start draws it before any request. Each is written to a
//! temporary file and renamed, so a quit mid-write leaves no half picture; older revisions are
//! deleted; a damaged one is deleted and fetched again.

use super::read_png;
use image::RgbaImage;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const PREFIX: &str = "picture-";
const EXTENSION: &str = ".png";

/// The account's folder in the cache folder.
#[derive(Clone, Debug)]
pub struct PictureCache {
    folder: PathBuf,
}

impl PictureCache {
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }

    /// `<cache>/account`, where the system keeps Orin's cache.
    pub fn system() -> Option<Self> {
        directories::ProjectDirs::from("com", "Breren", "Orin")
            .map(|dirs| Self::new(dirs.cache_dir().join("account")))
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    fn file(&self, revision: u64) -> PathBuf {
        self.folder.join(format!("{PREFIX}{revision}{EXTENSION}"))
    }

    /// The picture of `revision`, when it is kept and whole; a damaged one is deleted.
    pub fn load(&self, revision: u64) -> io::Result<Option<(Vec<u8>, RgbaImage)>> {
        let file = self.file(revision);
        let bytes = match fs::read(&file) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        match read_png(&bytes) {
            Ok(image) => Ok(Some((bytes, image))),
            Err(_) => {
                tracing::warn!(target: "orin::account", revision, "The cached picture is damaged; it is fetched again");
                fs::remove_file(&file)?;
                Ok(None)
            }
        }
    }

    /// Keep `png` as the picture of `revision`, and delete every other revision.
    pub fn keep(&self, revision: u64, png: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let file = self.file(revision);
        let temporary = self
            .folder
            .join(format!("{PREFIX}{revision}{EXTENSION}.tmp"));
        fs::write(&temporary, png)?;
        fs::rename(&temporary, &file)?;
        self.delete_except(Some(&file))
    }

    /// Delete every kept picture: signed out, deleted, or the account has none.
    pub fn clear(&self) -> io::Result<()> {
        self.delete_except(None)
    }

    fn delete_except(&self, keep: Option<&Path>) -> io::Result<()> {
        let entries = match fs::read_dir(&self.folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        for entry in entries {
            let path = entry?.path();
            let ours = path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(PREFIX));
            if ours && Some(path.as_path()) != keep {
                fs::remove_file(&path)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::PictureCache;
    use crate::picture::{SIDE, prepare};
    use image::{ImageEncoder, codecs::png::PngEncoder};

    fn png() -> Vec<u8> {
        let image = image::RgbaImage::from_pixel(SIDE, SIDE, image::Rgba([10, 120, 80, 255]));
        let mut bytes = Vec::new();
        PngEncoder::new(&mut bytes)
            .write_image(image.as_raw(), SIDE, SIDE, image::ExtendedColorType::Rgba8)
            .unwrap();
        prepare(&bytes).unwrap()
    }

    #[test]
    fn unit_a_kept_picture_loads_and_replaces_older_revisions() {
        let folder = tempfile::tempdir().unwrap();
        let cache = PictureCache::new(folder.path().join("account"));
        assert_eq!(cache.load(3).unwrap(), None, "nothing kept yet");
        cache.keep(3, &png()).unwrap();
        cache.keep(4, &png()).unwrap();
        assert_eq!(cache.load(3).unwrap(), None, "the older revision is gone");
        let (bytes, image) = cache.load(4).unwrap().unwrap();
        assert_eq!(bytes, png());
        assert_eq!(image.dimensions(), (SIDE, SIDE));
        let names: Vec<_> = std::fs::read_dir(cache.folder()).unwrap().collect();
        assert_eq!(names.len(), 1, "no temporary file is left");
    }

    #[test]
    fn unit_a_damaged_picture_is_deleted() {
        let folder = tempfile::tempdir().unwrap();
        let cache = PictureCache::new(folder.path());
        cache.keep(5, &png()[..100]).unwrap();
        assert_eq!(cache.load(5).unwrap(), None);
        assert!(!folder.path().join("picture-5.png").exists());
    }

    #[test]
    fn unit_clearing_deletes_only_the_pictures() {
        let folder = tempfile::tempdir().unwrap();
        let cache = PictureCache::new(folder.path());
        cache.keep(1, &png()).unwrap();
        std::fs::write(folder.path().join("other.txt"), "kept").unwrap();
        cache.clear().unwrap();
        assert!(!folder.path().join("picture-1.png").exists());
        assert!(folder.path().join("other.txt").exists());
        PictureCache::new(folder.path().join("missing"))
            .clear()
            .unwrap();
    }
}

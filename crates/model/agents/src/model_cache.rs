/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:09:57.140921
+ Revised: 	2026/12/02 16:35:24.261604
*/

//! The models each engine offers, kept between runs so Orin's model picker can list an engine
//! that has no session open: written each time a session or a probe (`model_probe.rs`) reads them.
//!
//! Doesn't own: reading the models from an agent (`options.rs`) or when they are read.

use crate::{ConfigOption, Provider};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// The file's name, beside the settings file.
pub const MODEL_CACHE_FILE: &str = "model-cache.json";
/// The most a cache file may hold; a bigger one is not read.
const MAX_CACHE_BYTES: u64 = 1024 * 1024;
const TARGET: &str = "orin::agents";

/// One engine's model option, and when it was read (seconds since the Unix epoch).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachedModels {
    pub option: ConfigOption,
    pub read_at: u64,
}

/// Each engine's models, as last read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelCache {
    engines: BTreeMap<Provider, CachedModels>,
}

/// The file as written: engines by id, so an engine this Orin doesn't know is passed over.
#[derive(Default, Serialize, Deserialize)]
struct CacheFile {
    engines: BTreeMap<String, CachedModels>,
}

impl ModelCache {
    /// Where the cache lives for the settings file at `settings`.
    pub fn path_beside(settings: &Path) -> PathBuf {
        settings.with_file_name(MODEL_CACHE_FILE)
    }

    /// The cache at `path`; empty when there is none yet. A file that can't be understood is
    /// logged and replaced with an empty one; one that can't be read at all is an error.
    pub fn load(path: &Path) -> Result<Self> {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error).context("The model cache could not be read."),
        };
        match parse(&bytes) {
            Ok(cache) => Ok(cache),
            Err(error) => {
                tracing::warn!(target: TARGET, %error, path = %path.display(), "model cache unreadable; replaced with an empty one");
                let empty = Self::default();
                empty.save(path)?;
                Ok(empty)
            }
        }
    }

    /// Replace the file at `path` with this cache, whole: written beside it, then renamed over it.
    pub fn save(&self, path: &Path) -> Result<()> {
        let file = CacheFile {
            engines: self
                .engines
                .iter()
                .map(|(provider, models)| (provider.id().to_owned(), models.clone()))
                .collect(),
        };
        let bytes = serde_json::to_vec_pretty(&file)?;
        let folder = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty());
        let folder = folder.unwrap_or(Path::new("."));
        fs::create_dir_all(folder).context("The model cache's folder could not be made.")?;
        let mut temporary = tempfile::NamedTempFile::new_in(folder)?;
        temporary.write_all(&bytes)?;
        temporary.as_file().sync_all()?;
        temporary
            .persist(path)
            .map_err(|error| error.error)
            .context("The model cache could not be replaced.")?;
        Ok(())
    }

    /// The models `provider` offered when last read.
    pub fn models(&self, provider: Provider) -> Option<&ConfigOption> {
        self.engines.get(&provider).map(|cached| &cached.option)
    }

    /// Keep `option` as `provider`'s models; `true` when that changes what is kept. Only the
    /// list counts: the model a session has chosen is its own.
    pub fn record(&mut self, provider: Provider, option: &ConfigOption) -> bool {
        let same = self
            .models(provider)
            .is_some_and(|kept| kept.id == option.id && kept.choices == option.choices);
        if same {
            return false;
        }
        let read_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        let option = option.clone();
        self.engines
            .insert(provider, CachedModels { option, read_at });
        true
    }
}

fn parse(bytes: &[u8]) -> Result<ModelCache> {
    anyhow::ensure!(
        bytes.len() as u64 <= MAX_CACHE_BYTES,
        "the model cache is over 1 MiB"
    );
    let file: CacheFile = serde_json::from_slice(bytes)?;
    let engines = file
        .engines
        .into_iter()
        .filter_map(|(id, models)| known_engine(&id).map(|provider| (provider, models)))
        .filter(|(_, models)| models.option.is_model())
        .collect();
    Ok(ModelCache { engines })
}

fn known_engine(id: &str) -> Option<Provider> {
    let provider = Provider::from_id(id);
    if provider.is_none() {
        tracing::debug!(target: TARGET, engine = id, "cached models of an unknown engine ignored");
    }
    provider
}

#[cfg(test)]
mod tests;

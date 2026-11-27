// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:12:37.003729
//+ Revised: 	2026/11/25 19:50:55.083082
// -----------------------------------------------------------------------------

//! Atomic preference replacement; invalid existing files are never reset implicitly.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use directories::ProjectDirs;
use tempfile::NamedTempFile;

use super::{SCHEMA_VERSION, SettingsError, WorkspaceSettings};
use serde_json::Value;

mod staging;

pub use staging::StagedSave;

const MAX_SETTINGS_BYTES: u64 = 1024 * 1024;

/// The settings file at one path. Clones share the record of the newest generation committed, so
/// writes made through them are ordered against each other.
#[derive(Clone, Debug)]
pub struct SettingsStore {
    path: PathBuf,
    committed: Arc<Mutex<u64>>,
}
impl SettingsStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            committed: Arc::default(),
        }
    }

    pub fn default_path() -> Result<PathBuf, SettingsError> {
        let directories =
            ProjectDirs::from("com", "Breren", "Orin").ok_or(SettingsError::NoConfigDirectory)?;
        Ok(directories.config_dir().join("workspace.json"))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> Result<WorkspaceSettings, SettingsError> {
        let settings = match self.read_json()? {
            Some(value) => WorkspaceSettings::from_json(value)?,
            None => return Ok(WorkspaceSettings::default()),
        };
        tracing::debug!(target: "orin::settings", "workspace settings restored");
        Ok(settings)
    }

    /// The stored JSON as written, or `None` when there is no settings file yet.
    fn read_json(&self) -> Result<Option<Value>, SettingsError> {
        let file = match orin_project::sharing::retry(|| File::open(&self.path)) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let mut bytes = Vec::new();
        file.take(MAX_SETTINGS_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_SETTINGS_BYTES {
            return Err(SettingsError::Invalid("settings file exceeds 1 MiB"));
        }
        Ok(Some(serde_json::from_slice(without_byte_order_mark(
            &bytes,
        ))?))
    }

    /// Replace the settings file, leaving out only what it cannot hold
    /// ([`WorkspaceSettings::savable`]); settings Orin could not have meant are refused whole.
    /// Unnumbered: the save is committed as the newest write made through this store.
    pub fn save(&self, settings: &WorkspaceSettings) -> Result<(), SettingsError> {
        self.stage(settings)?.commit(None).map(drop)
    }

    /// [`SettingsStore::save`] as write number `generation`. It replaces the file only when no
    /// newer generation was committed through this store or a clone of it, so a write that stalled
    /// can never land after a newer one. `Ok(false)` when it was superseded and nothing changed.
    pub fn save_as(
        &self,
        generation: u64,
        settings: &WorkspaceSettings,
    ) -> Result<bool, SettingsError> {
        self.stage(settings)?.commit(Some(generation))
    }

    /// Writes `settings` to a temporary file beside the settings file and changes nothing else.
    /// Only [`StagedSave::commit`] replaces the settings file.
    pub fn stage(&self, settings: &WorkspaceSettings) -> Result<StagedSave, SettingsError> {
        let settings = settings.savable();
        settings.validate()?;
        let bytes = to_bytes(&settings)?;
        let parent = self.parent_directory();
        fs::create_dir_all(parent)?;
        let temporary = write_temporary(parent, &bytes)?;
        Ok(StagedSave {
            store: self.clone(),
            settings,
            temporary,
        })
    }

    /// Skip identical writes, but only for a current-schema file: an older file that migrates to
    /// the same settings must still be rewritten, or it would be upgraded on every start.
    fn holds_identical(&self, settings: &WorkspaceSettings) -> Result<bool, SettingsError> {
        let Some(stored) = self.read_json()? else {
            return Ok(false);
        };
        let current = stored.get("schema_version") == Some(&Value::from(SCHEMA_VERSION));
        Ok(WorkspaceSettings::from_json(stored)? == *settings && current)
    }

    fn parent_directory(&self) -> &Path {
        self.path
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
    }

    /// Renames the complete temporary file over the settings file. A failed attempt hands the
    /// temporary file back; it is deleted if every attempt fails.
    fn replace_with(&self, temporary: NamedTempFile) -> Result<(), SettingsError> {
        let mut pending = Some(temporary);
        orin_project::sharing::retry(|| {
            let file = pending
                .take()
                .expect("temporary file is returned by each failed attempt");
            file.persist(&self.path).map(drop).map_err(|error| {
                pending = Some(error.file);
                error.error
            })
        })?;
        Ok(())
    }
}

/// The bytes after a leading UTF-8 byte order mark, which Notepad and Windows PowerShell add and JSON
/// parsers refuse. Orin itself always writes without one.
fn without_byte_order_mark(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes)
}

/// The settings file's bytes for `settings`, within the loader's limit: refused before anything is
/// written, so the last readable workspace survives.
fn to_bytes(settings: &WorkspaceSettings) -> Result<Vec<u8>, SettingsError> {
    let mut bytes = serde_json::to_vec_pretty(settings)?;
    bytes.push(b'\n');
    if bytes.len() as u64 > MAX_SETTINGS_BYTES {
        return Err(SettingsError::Invalid("settings file exceeds 1 MiB"));
    }
    Ok(bytes)
}

/// Writes `bytes` to a new temporary file beside the settings file, in one go.
fn write_temporary(parent: &Path, bytes: &[u8]) -> Result<NamedTempFile, SettingsError> {
    let mut temporary = NamedTempFile::new_in(parent)?;
    temporary.write_all(bytes)?;
    temporary.as_file().sync_all()?;
    Ok(temporary)
}

fn sync_directory(path: &Path) -> Result<(), SettingsError> {
    #[cfg(unix)]
    File::open(path)?.sync_all()?;
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

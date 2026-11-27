// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 12:53:06.069935
//+ Revised: 	2026/11/18 12:57:19.863376
// -----------------------------------------------------------------------------

//! Where the agent works and the path it is told: a real directory, in the form ACP accepts.

use anyhow::{Context, Result, ensure};
use std::path::{Path, PathBuf};

/// The folder the agent works in, as a real directory in the system's own form.
pub(super) fn working_directory(cwd: &Path) -> Result<PathBuf> {
    let cwd = cwd
        .canonicalize()
        .context("The agent working directory does not exist.")?;
    ensure!(
        cwd.is_dir(),
        "The agent working directory is not a directory."
    );
    Ok(orin_process::launch::native_path(&cwd))
}

pub(super) fn protocol_cwd(cwd: &Path) -> Result<String> {
    orin_process::launch::native_path(cwd)
        .into_os_string()
        .into_string()
        .ok()
        .context("The project path must be valid Unicode for ACP.")
}

#[cfg(all(test, windows))]
mod tests {
    use super::protocol_cwd;
    use std::path::Path;

    #[test]
    fn unit_acp_working_directory_preserves_drive_and_unc_absolute_paths() {
        assert_eq!(
            protocol_cwd(Path::new(r"\\?\C:\project")).unwrap(),
            r"C:\project"
        );
        assert_eq!(
            protocol_cwd(Path::new(r"\\?\UNC\server\share\project")).unwrap(),
            r"\\server\share\project"
        );
    }
}

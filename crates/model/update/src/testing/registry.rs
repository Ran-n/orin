// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/15 10:59:39.672918
//+ Revised: 	2026/11/16 13:53:08.456746
// -----------------------------------------------------------------------------

//! A registration like the installer's, in the real registry but under a key of its own
//! (`HKEY_CURRENT_USER\Software\Orin test …`), for the tests that check what Windows shows
//! for an installed Orin. Never the real registration; deleted when dropped.

use crate::registration::APP_PATH;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

/// A registration like the installer's, removed when dropped.
pub struct Installed {
    pub key: String,
    pub folder: PathBuf,
}

impl Installed {
    /// An installation of 0.3.0 in `folder`, as that version's installer registered it. `name`
    /// keeps tests that run at the same time apart.
    pub fn new(name: &str, folder: &Path) -> Self {
        let installed = Self {
            key: format!("Software\\Orin test {name}-{}", std::process::id()),
            folder: folder.to_path_buf(),
        };
        installed.set(APP_PATH, "REG_SZ", &installed.folder.to_string_lossy());
        installed.set("DisplayName", "REG_SZ", "Orin version 0.3.0");
        installed.set("DisplayVersion", "REG_SZ", "0.3.0");
        for name in ["MajorVersion", "VersionMajor"] {
            installed.set(name, "REG_DWORD", "0");
        }
        for name in ["MinorVersion", "VersionMinor"] {
            installed.set(name, "REG_DWORD", "3");
        }
        installed
    }

    pub fn executable(&self) -> PathBuf {
        self.folder.join("orin.exe")
    }

    pub fn reg(&self, arguments: &[&str]) -> std::process::Output {
        Command::new("reg")
            .arg(arguments[0])
            .arg(format!("HKCU\\{}", self.key))
            .args(&arguments[1..])
            .output()
            .expect("run reg.exe")
    }

    pub fn set(&self, name: &str, kind: &str, data: &str) {
        let output = self.reg(&["add", "/v", name, "/t", kind, "/d", data, "/f"]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// The value as `reg query` prints it: text as is, numbers as `0x…`.
    pub fn value(&self, name: &str) -> String {
        let output = self.reg(&["query", "/v", name]);
        assert!(output.status.success(), "{name} is missing");
        let text = String::from_utf8_lossy(&output.stdout);
        let line = text
            .lines()
            .find(|line| line.trim_start().starts_with(name))
            .unwrap_or_else(|| panic!("{name} not in {text}"));
        let kind = line.find("REG_").expect("a value type");
        line[kind..]
            .split_once("    ")
            .map(|(_, data)| data.trim().to_owned())
            .unwrap_or_default()
    }
}

impl Drop for Installed {
    fn drop(&mut self) {
        let output = self.reg(&["delete", "/f"]);
        if !output.status.success() && !std::thread::panicking() {
            panic!("the test key {} was left behind", self.key);
        }
    }
}

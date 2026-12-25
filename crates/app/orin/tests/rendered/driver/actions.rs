/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:49.767776
+ Revised: 	2026/12/24 16:12:53.298628
*/

//! Acting on the window as a user would, and waiting for what follows.

use super::*;
use image::RgbImage;
use std::fs;

/// How long a control gets to be drawn before a click on it fails.
const DRAWN_LIMIT: Duration = Duration::from_secs(10);

/// The keys that do on this system what `keys` do on Windows and Linux: on macOS the app's own shortcuts
/// use Command (`crates/ui/shared/src/keymap/actions.rs`). The rest are the same everywhere.
fn system_keys(keys: &str) -> String {
    const WITH_COMMAND: [&str; 14] = [
        "ctrl-1",
        "ctrl-2",
        "ctrl-b",
        "ctrl-j",
        "ctrl-n",
        "ctrl-enter",
        "ctrl-alt-b",
        "ctrl-shift-a",
        "ctrl-shift-e",
        "ctrl-shift-enter",
        "ctrl-shift-g",
        "ctrl-shift-n",
        "ctrl-shift-t",
        "ctrl-,",
    ];
    if cfg!(target_os = "macos") && WITH_COMMAND.contains(&keys) {
        return keys.replacen("ctrl-", "cmd-", 1);
    }
    keys.to_owned()
}

impl AppDriver {
    /// The centre of an enabled control, in logical window coordinates, once it is drawn: what the
    /// step before opened may still be on its way, and what is drawn may still move for it, so it has
    /// to be at the same place in two frames.
    pub(crate) fn control_center(&mut self, id: &str) -> Result<(f64, f64)> {
        let deadline = Instant::now() + DRAWN_LIMIT;
        let mut before = None;
        loop {
            self.window.wake()?;
            self.request(json!({"command": "drawn"}))?;
            let found = center_of(&self.state()?, id);
            let late = Instant::now() >= deadline;
            match found {
                Ok(at) if late || before == Some(at) => return Ok(at),
                Ok(at) => before = Some(at),
                Err(error) if late => return Err(error),
                Err(_) => before = None,
            }
        }
    }

    /// Wait until the saved settings file satisfies `predicate` (saves can trail the state).
    pub fn wait_for_saved(
        &self,
        description: &str,
        predicate: impl Fn(&Value) -> bool,
    ) -> Result<Value> {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            // The file may not exist yet; a read error is kept for the timeout message, and never
            // satisfies a check: one for a missing value would pass on a file that couldn't be read.
            let (saved, problem) = match self.saved_settings() {
                Ok(saved) => (saved, None),
                Err(error) => (Value::Null, Some(error)),
            };
            if problem.is_none() && predicate(&saved) {
                return Ok(saved);
            }
            if Instant::now() > deadline {
                match problem {
                    Some(error) => bail!("timed out waiting for saved {description}: {error:#}"),
                    None => bail!("timed out waiting for saved {description}: {saved}"),
                }
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    pub fn click(&mut self, id: &str) -> Result<()> {
        let (x, y) = self.control_center(id)?;
        self.window.click(x, y)?;
        thread::sleep(Duration::from_millis(120));
        Ok(())
    }

    /// Right-click the centre of a control, as a menu's tab is right-clicked.
    pub fn right_click(&mut self, id: &str) -> Result<()> {
        let (x, y) = self.control_center(id)?;
        self.window.right_click(x, y)?;
        thread::sleep(Duration::from_millis(120));
        Ok(())
    }

    /// Drag a control (such as a region divider) horizontally by `dx` logical pixels.
    pub fn drag(&mut self, id: &str, dx: f64) -> Result<()> {
        self.drag_by(id, dx, 0.0)
    }

    /// Drag a control by `dx` across and `dy` down, in logical pixels.
    pub fn drag_by(&mut self, id: &str, dx: f64, dy: f64) -> Result<()> {
        let (x, y) = self.control_center(id)?;
        self.window.drag((x, y), (x + dx, y + dy))?;
        thread::sleep(Duration::from_millis(200));
        Ok(())
    }

    /// Hand `paths` to the selected agent's message box as a drop would.
    #[cfg(feature = "agent-fixture")]
    pub fn attach(&mut self, paths: &[std::path::PathBuf]) -> Result<()> {
        self.request(json!({"command": "attach", "paths": paths}))?;
        Ok(())
    }

    /// Have the next file or folder picker answer `path` without opening, as if it were chosen.
    pub fn answer_next_pick(&mut self, path: &std::path::Path) -> Result<()> {
        self.request(json!({"command": "pick", "paths": [path]}))?;
        Ok(())
    }

    /// Drop `path` on the account's avatar, as a drag from the file manager would.
    pub fn drop_picture(&mut self, path: &std::path::Path) -> Result<()> {
        self.request(json!({"command": "drop_picture", "paths": [path]}))?;
        Ok(())
    }

    /// Press a shortcut such as `ctrl-b` through the app's keymap.
    pub fn press(&mut self, keys: &str) -> Result<()> {
        let keys = system_keys(keys);
        self.request(json!({"command": "key", "keys": keys}))?;
        thread::sleep(Duration::from_millis(150));
        Ok(())
    }

    /// The settings file the app wrote to its isolated scratch folder.
    pub fn saved_settings(&self) -> Result<Value> {
        let path = self.scratch.path().join("settings.json");
        let text = fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        Ok(serde_json::from_str(&text)?)
    }

    pub fn wait_for(
        &mut self,
        description: &str,
        predicate: impl Fn(&Value) -> bool,
    ) -> Result<Value> {
        self.wait_for_with(description, Wait::default(), predicate)
    }

    /// The window once Git has answered, its code has its colours and two captures match.
    pub fn capture_settled(&mut self) -> Result<RgbImage> {
        self.wait_for("Git's answer and the code's colours", |state| {
            state["git_awaited"] == false && state["colours_settled"] == true
        })?;
        self.window.capture_settled()
    }

    /// `wait_for` with its own time limit and polling interval, for a long wait such as a paced
    /// stream, where frequent state requests would add to the cost being measured.
    pub fn wait_for_with(
        &mut self,
        description: &str,
        wait: Wait,
        predicate: impl Fn(&Value) -> bool,
    ) -> Result<Value> {
        let deadline = Instant::now() + wait.within;
        loop {
            let state = self.state()?;
            if predicate(&state) {
                return Ok(state);
            }
            if Instant::now() > deadline {
                bail!(
                    "timed out waiting for {description}: {state}\n{}",
                    self.logs()
                );
            }
            thread::sleep(wait.every);
        }
    }

    pub fn logs(&self) -> String {
        fs::read_to_string(self.scratch.path().join("app.log"))
            .unwrap_or_else(|error| format!("app log unavailable: {error}"))
    }

    /// After a clean shutdown: the app's log file has its exit line and none of `private`
    /// (terminal input, agent text), which must never be logged.
    pub fn assert_log_file_keeps_private(&self, private: &[&str]) -> Result<()> {
        let path = self.scratch.path().join("logs").join("orin.log");
        let log =
            fs::read_to_string(&path).with_context(|| format!("{} unreadable", path.display()))?;
        ensure!(
            log.contains("\"orin::exit\""),
            "the log file has no exit line"
        );
        for text in private {
            ensure!(
                !log.contains(text),
                "the log file holds private text {text:?}"
            );
        }
        Ok(())
    }
}

/// How long `wait_for_with` waits in all, and how often it asks for the state meanwhile.
#[derive(Clone, Copy, Debug)]
pub struct Wait {
    pub within: Duration,
    pub every: Duration,
}

impl Default for Wait {
    fn default() -> Self {
        // Only a failing test waits this long: starting a process, as each Git read does, can take
        // seconds on a machine kept busy by other builds.
        Self {
            within: Duration::from_secs(30),
            every: Duration::from_millis(100),
        }
    }
}

/// The centre of enabled control `id` among those `state` reports (the main window's, or a chat
/// window's), in logical window coordinates.
pub(crate) fn center_of(state: &Value, id: &str) -> Result<(f64, f64)> {
    let control = state["controls"]
        .as_array()
        .context("state.controls must be an array")?
        .iter()
        .find(|control| control["id"] == id)
        .with_context(|| format!("control {id:?} absent: {state}"))?;
    ensure!(control["enabled"] == true, "control {id:?} is disabled");
    let coordinate = |key: &str| {
        control[key]
            .as_f64()
            .with_context(|| format!("missing control {key}"))
    };
    Ok((
        coordinate("x")? + coordinate("width")? / 2.0,
        coordinate("y")? + coordinate("height")? / 2.0,
    ))
}

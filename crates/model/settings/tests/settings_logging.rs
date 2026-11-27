// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 15:30:36.180884
//+ Revised: 	2026/11/26 15:30:36.180884
// -----------------------------------------------------------------------------

//! What loading the settings logs, in a test program of its own: a log caught on one thread
//! misses events while other tests in the same program use the same places.

use orin_settings::{RegionId, WorkspaceSettings};
use serde_json::json;

/// What `run` logged.
fn logged(run: impl FnOnce()) -> String {
    let captured = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || Captured(writer.clone()))
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, run);
    let bytes = captured.lock().unwrap().clone();
    String::from_utf8_lossy(&bytes).into_owned()
}

struct Captured(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn regression_a_region_only_a_newer_orin_knows_is_dropped_with_a_warning() {
    // It was dropped without a word, unlike every other unknown choice.
    let file = json!({
        "schema_version": 3,
        "layout": {"workbench": {"order": ["sidebar", "timeline", "editor"]}},
    });
    let log = logged(|| {
        let settings = WorkspaceSettings::from_json(file).unwrap();
        assert_eq!(
            settings.layout.workbench.order[..2],
            [RegionId::Sidebar, RegionId::Editor]
        );
    });
    assert!(
        log.contains("unknown choice") && log.contains("timeline"),
        "{log}"
    );
}

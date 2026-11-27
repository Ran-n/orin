// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 14:19:29.712841
//+ Revised: 	2026/11/18 00:34:02.118104
// -----------------------------------------------------------------------------

//! The window's title: "Orin — <project>", with "(N) " in front while N agents need you, so the
//! taskbar shows it even when Orin is behind other windows.

use crate::workspace::Workspace;
use gpui::{App, Context, Window};

/// The title for `project` (the open folder's name, if any) with `waiting` agents needing you.
pub fn window_title(project: Option<&str>, waiting: usize) -> String {
    let base = match project {
        Some(project) => format!("Orin — {project}"),
        None => "Orin".to_owned(),
    };
    match waiting {
        0 => base,
        waiting => format!("({waiting}) {base}"),
    }
}

impl Workspace {
    pub(super) fn current_title(&self, cx: &App) -> String {
        let waiting = self.agent_list.read(cx).needing_you(cx);
        window_title(self.folder_name(cx).as_deref(), waiting)
    }

    /// Set the title when what it says has changed.
    pub(super) fn sync_window_title(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.current_title(cx);
        if title != self.window_title {
            window.set_window_title(&title);
            self.window_title = title;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::window_title;

    #[test]
    fn unit_the_title_names_the_project_and_counts_who_waits() {
        assert_eq!(window_title(None, 0), "Orin");
        assert_eq!(window_title(Some("fixture"), 0), "Orin — fixture");
        assert_eq!(window_title(Some("fixture"), 2), "(2) Orin — fixture");
        assert_eq!(window_title(None, 1), "(1) Orin");
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:40.983223
+ Revised: 	2026/12/27 04:09:31.812925
*/

//! The window's state as the test driver reads it, one group of fields per concern.

use super::agents_state::{accounts_state, draft_state, english, providers_state, switch_state};
use crate::shared::SharedAccess;
use crate::{project_model::GitAnswer, workspace::Workspace};
use gpui::{App, Window};
use orin_markdown as markdown;
use orin_project::GitStatus;
use orin_settings::{Page, ViewerMode};
use serde_json::{Map, Value, json};
use std::{collections::BTreeMap, path::Path};

/// The path with forward slashes on every system, as tests write it.
pub(super) fn slashed(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Whether this build is a debug build. The resource budgets only mean something for
/// a release build, so their tests read this flag and skip a debug app.
fn build_state() -> Value {
    json!({"debug_build": cfg!(debug_assertions)})
}

fn git_state(git: &GitStatus) -> Value {
    let files: BTreeMap<String, &str> = git
        .files
        .iter()
        .map(|(path, status)| (slashed(path), status.letter()))
        .collect();
    let ignored: Vec<String> = git.ignored.iter().map(|path| slashed(path)).collect();
    json!({"branch": git.branch, "files": files, "ignored": ignored})
}

impl Workspace {
    pub(super) fn driver_state(&self, window: &Window, cx: &App) -> Value {
        let sections = [
            build_state(),
            self.project_state(cx),
            self.layout_state(window, cx),
            self.appearance_state(cx),
            self.update_state(cx),
            self.session_state(cx),
            self.editor_state(cx),
            self.changes_state(cx),
            self.orin_account_state(cx),
            self.chats_state(cx),
        ];
        let mut state = Map::new();
        for section in sections {
            if let Value::Object(fields) = section {
                state.extend(fields);
            }
        }
        Value::Object(state)
    }

    fn project_state(&self, cx: &App) -> Value {
        let model = self.project_model.read(cx);
        let selected = self.settings(cx).selected_file.as_deref();
        json!({
            "project_root": model.root().map(Path::to_string_lossy),
            "selected_file": selected.map(slashed),
            "viewer_mode": self.settings(cx).viewer_mode.key(),
            "markdown_preview": self.settings(cx).markdown_preview,
            "previewing": self.code_view.read(cx).previewing_markdown(cx),
            "preview_text": self.preview_text(cx),
            "recent_projects": self.settings(cx).recent_projects,
            "git": model.git.as_ref().map(git_state),
            "git_failed": model.git_answer == GitAnswer::Failed,
            "git_awaited": model.project.is_some() && model.git_answer == GitAnswer::Awaited,
        })
    }

    /// The Markdown preview as plain text, while it is shown.
    fn preview_text(&self, cx: &App) -> Option<String> {
        let code = self.code_view.read(cx);
        let editor = code
            .editor
            .as_ref()
            .filter(|_| code.previewing_markdown(cx))?;
        let blocks = markdown::parse(editor.read(cx).buffer().text());
        Some(markdown::plain_text(&blocks))
    }

    fn layout_state(&self, window: &Window, cx: &App) -> Value {
        let page = self.settings(cx).page.map(|page| match page {
            Page::Welcome => "welcome",
            Page::Settings(_) => "settings",
        });
        let section = self.settings(cx).settings_section();
        json!({
            "layout": self.regions_state(window, cx),
            "settings_page": section.map(|section| section.key()),
            "page": page,
            "window_width": f32::from(window.viewport_size().width),
            "controls": self.controls.borrow().values().collect::<Vec<_>>(),
            "error": self.error(cx),
            "window_title": self.window_title,
        })
    }

    fn appearance_state(&self, cx: &App) -> Value {
        let appearance = &self.settings(cx).appearance;
        json!({
            "language": orin_i18n::current().code(),
            "theme": appearance.theme.key(),
            "text_size": appearance.text_size,
            "interface_font": appearance.interface_font,
            "code_font": appearance.code_font,
            "font_count": self.settings_page.read(cx).font_names.as_ref().map(Vec::len),
        })
    }

    fn update_state(&self, cx: &App) -> Value {
        let bar = self.update_bar.read(cx);
        let update = &bar.state;
        let offered = update
            .status
            .as_ref()
            .and_then(orin_update::check::UpdateStatus::offered);
        let installed = update.installed.as_ref();
        json!({"update": {
            "status": english(|| bar.update_status_text(cx)),
            "checking": update.checking,
            "banner": update.banner_visible(),
            "offered": offered.map(ToString::to_string),
            "downloading": update.downloading.as_ref().map(|downloading| downloading.read),
            "installed": installed.map(|(version, _)| version.to_string()),
            "check_automatically": self.settings(cx).updates.check_automatically,
            "skipped_version": self.settings(cx).updates.skipped_version,
        }})
    }

    fn session_state(&self, cx: &App) -> Value {
        let panel = self.terminal.read(cx);
        let (terminal, starting) = (panel.snapshot(cx), panel.starting());
        let list = self.agent_list.read(cx);
        json!({
            "accounts": accounts_state(list),
            "accounts_checking": list.accounts_checking,
            "terminal": {
                "running": terminal.is_some_and(|shell| shell.running),
                "starting": starting,
                "output": terminal.map_or("", |shell| shell.text.as_str()),
            },
            "agents": providers_state(list),
            "model_probes": list.running_probes(),
            "agent_sessions": list.agents.iter().map(|tab| &tab.view.read(cx).snapshot).collect::<Vec<_>>(),
            "agent_drafts": list.agents.iter().map(|tab| draft_state(tab.view.read(cx), cx)).collect::<Vec<_>>(),
            "agent_change_notes": list.agents.iter().map(|tab| tab.view.read(cx).change_notes()).collect::<Vec<_>>(),
            "agent_switching": list.agents.iter().map(|tab| switch_state(tab.view.read(cx))).collect::<Vec<_>>(),
            "open_projects": list.project_rows(cx).iter().map(|row| json!({
                "name": row.name, "state": english(|| row.state.label()), "unread": row.unread, "shown": row.shown,
            })).collect::<Vec<_>>(),
            "active_agent": self.settings(cx).active_session,
            "unread_agents": (0..list.agents.len()).filter(|index| list.is_unread(*index)).collect::<Vec<_>>(),
        })
    }

    fn editor_state(&self, cx: &App) -> Value {
        let code = self.code_view.read(cx);
        let editor = code.editor.as_ref().map(|editor| editor.read(cx));
        let text = editor.map(|editor| editor.buffer().text());
        let editing = self.settings(cx).viewer_mode == ViewerMode::File;
        // The file view shows the editor's text; the diff views show what Git answered.
        let viewer = text.filter(|_| editing).unwrap_or(&*code.content);
        let (scrolled, scrollable, lines) = code.diff.scroll_position();
        json!({
            "diff": {"scrolled": scrolled, "scrollable": scrollable, "lines": lines},
            "viewer_text": viewer,
            "colours_settled": orin_ui_shared::highlight::settled(),
            "editor_text": text,
            "editor_first_line": editor.and_then(|editor| editor.first_visible_line()),
            "editor_dirty": editor.is_some_and(|editor| editor.dirty()),
            "editor_conflict": editor.is_some_and(|editor| editor.disk.conflict()),
            "editor_find": editor.and_then(|editor| editor.find.as_ref()).map(|find| json!({
                "count": find.matches.len(),
                "current": find.current.map(|index| index + 1),
            })),
        })
    }
}

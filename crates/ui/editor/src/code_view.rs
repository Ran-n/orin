/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:28.634762
+ Revised: 	2026/12/27 03:40:23.428446
*/

//! The open file as a component: its editor, a Markdown preview, or its unstaged or staged Git
//! diff, read from the [`ProjectModel`] it observes.
//!
//! Which file is open, and how it is shown, are settings, so they survive a restart; what was
//! read from disk, and the editor over it, live here.

mod disk;
mod file_io;
mod files;
mod keyboard;
mod results;
#[cfg(all(test, feature = "test-support"))]
pub(crate) mod tests;
mod viewer;

pub use disk::ConflictOver;
pub use keyboard::CODE_CONTEXT;

use super::{
    controls::Controls,
    diff_view::DiffList,
    editor::TextEditor,
    events::EventSender,
    markdown_view::PreviewList,
    project_model::{ProjectEvent, ProjectModel},
    sentence::Sentence,
    shared::{Shared, SharedAccess},
    texts,
};
use gpui::{App, Context, Entity, FocusHandle};
use orin_markdown::ParseCache;
use orin_project::FileContent;
use orin_settings::ViewerMode;
use std::{path::PathBuf, rc::Rc};

/// Said when what the view shows can't change under unsaved edits.
const MOVE_REFUSED: Sentence = Sentence(texts::move_refused);

/// Whether the view followed the settings to the document they name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follow {
    /// It shows, or is reading, the settings' document.
    Followed,
    /// Unsaved edits or a save in flight hold the view where it was; the settings should go back.
    HeldByEdits,
}

/// What the read behind the view has answered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Answer {
    #[default]
    Awaited,
    NoChanges,
    Arrived,
    /// It couldn't be read, or the read not started, and why.
    Failed(Sentence),
}

/// Which editor group and file this view shows, and the counters that tell a late answer from a
/// current one.
#[derive(Default)]
pub struct Showing {
    /// The editor group this view shows: 0, or 1 for Workbench's second group.
    pub group: usize,
    /// The file and view last read, to tell whether the settings now name another.
    pub shown: Option<(PathBuf, ViewerMode)>,
    /// Raised by each read of the open file or its diff, and whenever what is shown changes under
    /// a read still on its way (a refused read, a save starting, the editor shown again), so the
    /// late answer is ignored.
    pub file_generation: u64,
    /// Raised by each document opened in the editor or let go (another file, closed, the folder
    /// closed), so a save of the one before is ignored, and by each save that lands, so a check
    /// that may have read the file before the save wrote it is too.
    pub document_generation: u64,
    /// The next read of the open file takes its text over the editor's, edits and all, instead of
    /// opening a new editor (Reload from disk).
    pub reloading: bool,
    /// The file the last check of the disk could not read, and why: said once, not at every change
    /// on disk, until it can be read again.
    pub unreadable: Option<(PathBuf, Sentence)>,
    /// What the file held on disk when its unsaved edits were last said to be in conflict with it:
    /// said once, not at every change on disk, until it holds something else.
    pub conflict: Option<FileContent>,
    /// Why the last save failed, until no unsaved edits are left (saved, undone, the disk's text
    /// taken) or the folder closes. A save refused for a change on disk is the conflict, said as one.
    pub failed_save: Option<Sentence>,
    /// The change this view last refused (another file, a reload), until what held it back is
    /// settled: another group's refusal says the same words, and stays.
    pub refused: Option<Sentence>,
}

pub struct CodeView {
    shared: Entity<Shared>,
    pub(crate) controls: Controls,
    sender: EventSender,
    pub(crate) project: Entity<ProjectModel>,
    /// A diff, or why the file couldn't be shown; empty while it loads. Set with
    /// `set_content`, which also hands it to the diff list.
    pub content: Rc<str>,
    /// What `content` is.
    pub(crate) answer: Answer,
    /// `content` as rows, drawn only where they are on screen.
    pub diff: DiffList,
    pub editor: Option<Entity<TextEditor>>,
    /// The keyboard while the view has it and its editor isn't there to take it.
    focus: FocusHandle,
    /// The Markdown preview's last parse, reused while the text is unchanged.
    pub(crate) markdown_cache: ParseCache,
    /// The preview's rows and scroll position.
    pub(crate) preview_list: PreviewList,
    /// Which group and file this view shows, and the reads and saves in flight for it.
    pub showing: Showing,
}

impl SharedAccess for CodeView {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl CodeView {
    /// The view over `project`, from the window's shared base: its settings, controls and events.
    pub fn new(
        parts: (Entity<Shared>, Controls, EventSender),
        project: Entity<ProjectModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::watch_project(&project, cx);
        let (shared, controls, sender) = parts;
        Self {
            shared,
            controls,
            sender,
            project,
            content: "".into(),
            answer: Answer::default(),
            diff: DiffList::default(),
            editor: None,
            // A tab stop, so the diff or the preview can be reached and scrolled from the keyboard.
            focus: cx.focus_handle().tab_stop(true),
            markdown_cache: ParseCache::default(),
            preview_list: PreviewList::default(),
            showing: Showing::default(),
        }
    }

    /// Redraw when the project changes, and check the open file when the folder changes on disk.
    fn watch_project(project: &Entity<ProjectModel>, cx: &mut Context<Self>) {
        cx.observe(project, |_, _, cx| cx.notify()).detach();
        cx.subscribe(project, |view, _, event, cx| match event {
            ProjectEvent::ChangedOnDisk => view.changed_on_disk(cx),
        })
        .detach();
    }

    /// The same view for editor group `group` (Workbench's second group is 1).
    pub fn in_group(mut self, group: usize) -> Self {
        self.showing.group = group;
        self
    }

    /// A control id, told apart from the first group's in the second.
    pub fn control_id(&self, base: &str) -> String {
        match self.showing.group {
            0 => base.to_owned(),
            group => format!("{base}-{}", group + 1),
        }
    }

    /// The file this group shows, if any.
    pub fn open_file<'a>(&self, cx: &'a App) -> Option<&'a PathBuf> {
        self.settings(cx).document_file(self.showing.group)
    }

    pub fn viewer_mode(&self, cx: &App) -> ViewerMode {
        self.settings(cx).document_mode(self.showing.group)
    }

    /// The open file has unsaved edits or a save in flight, so it must not be replaced.
    pub fn editor_busy(&self, cx: &App) -> bool {
        self.editor.as_ref().is_some_and(|editor| {
            let editor = editor.read(cx);
            editor.dirty() || editor.saving
        })
    }

    /// A save is on its way to disk.
    pub fn saving(&self, cx: &App) -> bool {
        self.editor
            .as_ref()
            .is_some_and(|editor| editor.read(cx).saving)
    }

    /// The folder was closed: nothing from it stays on screen.
    pub fn forget(&mut self, cx: &mut Context<Self>) {
        self.own_messages_over(cx);
        self.showing.shown = None;
        self.showing.file_generation += 1;
        self.showing.document_generation += 1;
        self.drop_editor(cx);
        // With the editor gone, nothing holds a refusal any more.
        self.edits_settled(cx);
        self.await_answer();
        self.diff.reset_scroll();
        cx.notify();
    }

    /// Show the settings' file for this group when it isn't the one shown (a tab moved in or
    /// out); a group whose file stayed keeps its editor and any unsaved edits.
    pub fn show_document_if_changed(&mut self, cx: &mut Context<Self>) -> Follow {
        let wanted = self
            .open_file(cx)
            .cloned()
            .map(|path| (path, self.viewer_mode(cx)));
        if wanted == self.showing.shown {
            return Follow::Followed;
        }
        self.show_document(cx)
    }

    /// Show the file the settings now name for this group, or nothing. An editor with unsaved
    /// edits is never dropped for it: the view then stays as it is and says so.
    pub fn show_document(&mut self, cx: &mut Context<Self>) -> Follow {
        if self.editor_busy(cx) {
            tracing::warn!(target: "orin::desktop", group = self.showing.group, "unsaved edits held the editor on its file");
            self.say_own_refusal(MOVE_REFUSED, cx);
            return Follow::HeldByEdits;
        }
        if self.open_file(cx).is_none() {
            self.forget(cx);
            return Follow::Followed;
        }
        self.showing.file_generation += 1;
        self.showing.document_generation += 1;
        self.drop_editor(cx);
        self.diff.reset_scroll();
        self.load_selected_file(cx);
        Follow::Followed
    }

    /// Show `text` in place of the editor: a diff, or why there is none.
    pub(crate) fn set_content(&mut self, text: impl Into<Rc<str>>, answer: Answer) {
        let text = text.into();
        match answer {
            Answer::Arrived => self.diff.show(text.clone()),
            Answer::Awaited | Answer::NoChanges | Answer::Failed(_) => {
                self.diff.show_plain(text.clone());
            }
        }
        self.content = text;
        self.answer = answer;
    }

    /// Say `why` in place of what could not be read.
    pub(crate) fn show_failure(&mut self, why: Sentence) {
        self.set_content(why.text(), Answer::Failed(why));
    }

    /// Whether `why` is already shown in place of what could not be read.
    pub(crate) fn shows_failure(&self, why: Sentence) -> bool {
        self.failure() == Some(why)
    }

    /// What is shown in place of what could not be read.
    pub(crate) fn failure(&self) -> Option<Sentence> {
        match self.answer {
            Answer::Failed(why) => Some(why),
            Answer::Awaited | Answer::NoChanges | Answer::Arrived => None,
        }
    }

    /// What could not be read is being read again, or was: the banner stops saying it can't.
    pub(crate) fn failure_over(&self, cx: &mut Context<Self>) {
        if let Some(why) = self.failure() {
            self.clear_error_saying(why, cx);
        }
    }

    /// Nothing to show until the read's answer arrives.
    pub(crate) fn await_answer(&mut self) {
        self.set_content("", Answer::Awaited);
    }

    /// A folder opened: an editor with nothing left to save goes with the one before.
    pub fn close_idle_editor(&mut self, cx: &mut Context<Self>) {
        if self.editor_busy(cx) {
            return;
        }
        self.forget(cx);
    }
}

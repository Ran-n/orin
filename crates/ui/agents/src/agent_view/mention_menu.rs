// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:50.692294
//+ Revised: 	2026/11/30 05:41:50.692294
// -----------------------------------------------------------------------------

//! The `@` mention menu at work: reading the project's files off the UI thread (once, then again
//! after the folder changes or the setting does), which rows it shows, and what picking one does.
//!
//! Doesn't own: the mention rules (`mentions.rs`), the files' ranking (`orin_project::ranked`) or
//! how the menu is drawn (`agent_layout/mention_menu.rs`).

use super::{
    AgentView,
    commands::Move,
    mentions::{MentionMenu, TypedMention, mention_text, typed_mention},
};
use gpui::{App, Context, ScrollHandle, Window};
use orin_project::{Ignored, MAX_RANKED, Mentionable, Project, ProjectError, ranked};
use std::{rc::Rc, sync::Arc, time::Instant};

/// Reads Settings › Agents' choice of whether ignored files are listed.
pub type IgnoredSetting = Rc<dyn Fn(&App) -> Ignored>;

/// The project's mentionable files as last read.
#[derive(Clone, Debug, Default)]
pub enum FileList {
    #[default]
    Unread,
    Finding,
    Found(Arc<Mentionable>),
    /// Why they couldn't be read, shown in the menu.
    Failed(String),
}

/// What the mention menu keeps: the files, how they were read, and the menu's own choices.
pub struct Mentions {
    pub files: FileList,
    /// The choice the files were read with; another one reads them again.
    read_with: Option<Ignored>,
    /// The folder changed since they were read.
    stale: bool,
    pub setting: IgnoredSetting,
    pub menu: MentionMenu,
    pub scroll: ScrollHandle,
}

impl Default for Mentions {
    fn default() -> Self {
        Self {
            files: FileList::Unread,
            read_with: None,
            stale: false,
            setting: Rc::new(|_| Ignored::LeftOut),
            menu: MentionMenu::default(),
            scroll: ScrollHandle::new(),
        }
    }
}

/// What the open menu shows.
pub enum MentionRows<'a> {
    Finding,
    Failed(&'a str),
    Found {
        list: &'a Mentionable,
        rows: Vec<usize>,
    },
}

impl AgentView {
    /// The mention the caret is in, while the menu is open for it.
    pub fn typed_mention<'a>(&self, cx: &'a App) -> Option<TypedMention<'a>> {
        let buffer = self.composer.read(cx).buffer();
        let draft = buffer.text();
        if self.mentions.menu.dismissed(draft) {
            return None;
        }
        typed_mention(draft, buffer.selection().end)
    }

    /// What the open mention menu shows; `None` while it is closed.
    pub fn mention_rows<'a>(&'a self, cx: &'a App) -> Option<MentionRows<'a>> {
        let typed = self.typed_mention(cx)?.typed;
        Some(match &self.mentions.files {
            FileList::Unread | FileList::Finding => MentionRows::Finding,
            FileList::Failed(error) => MentionRows::Failed(error),
            FileList::Found(list) => MentionRows::Found {
                rows: ranked(&list.paths, typed, MAX_RANKED),
                list,
            },
        })
    }

    /// The paths of the open menu's rows, best first; empty while nothing can be picked.
    pub fn mention_paths(&self, cx: &App) -> Option<Vec<String>> {
        Some(match self.mention_rows(cx)? {
            MentionRows::Found { list, rows } => rows
                .iter()
                .map(|&index| list.paths[index].clone())
                .collect(),
            _ => Vec::new(),
        })
    }

    pub(super) fn step_mention(&mut self, paths: &[String], way: Move) {
        let rows: Vec<&str> = paths.iter().map(String::as_str).collect();
        let row = self.mentions.menu.step(&rows, way);
        self.mentions.scroll.scroll_to_item(row);
    }

    /// Which of `paths` is highlighted.
    pub fn highlighted_mention(&self, paths: &[String]) -> usize {
        let rows: Vec<&str> = paths.iter().map(String::as_str).collect();
        self.mentions.menu.highlighted_row(&rows)
    }

    pub(super) fn dismiss_mentions(&mut self, cx: &App) {
        let draft = self.composer.read(cx).buffer().text().to_owned();
        self.mentions.menu.dismiss(&draft);
    }

    /// Put `@path ` in place of the mention being typed, the caret after it.
    pub fn pick_mention(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(range) = self.typed_mention(cx).map(|typed| typed.range) else {
            return;
        };
        let inserted = mention_text(path);
        self.composer.update(cx, |editor, cx| {
            editor.replace(range, &inserted, cx);
            editor.anchor = editor.buffer().selection().end;
        });
        self.mentions.menu.picked();
        window.focus(&self.composer.read(cx).focus);
        cx.notify();
    }

    /// The draft changed: Escape's choice for another text is forgotten, and an open menu has the
    /// project's files read if they aren't yet, or are out of date.
    pub(super) fn mention_draft_changed(&mut self, cx: &mut Context<Self>) {
        let draft = self.composer.read(cx).buffer().text().to_owned();
        self.mentions.menu.draft_changed(&draft);
        if self.typed_mention(cx).is_some() {
            self.read_mentionable_if_due(cx);
        }
    }

    /// The project's files changed on disk or were refreshed: read them again when next needed,
    /// or now while the menu is open.
    pub fn project_files_changed(&mut self, cx: &mut Context<Self>) {
        self.mentions.stale = true;
        if self.typed_mention(cx).is_some() {
            self.read_mentionable_if_due(cx);
        }
    }

    fn read_mentionable_if_due(&mut self, cx: &mut Context<Self>) {
        let ignored = (self.mentions.setting)(cx);
        let mentions = &self.mentions;
        let finding = matches!(mentions.files, FileList::Finding);
        let current = mentions.read_with == Some(ignored) && !mentions.stale;
        let read = matches!(mentions.files, FileList::Found(_) | FileList::Failed(_));
        if !(finding || read && current) {
            self.read_mentionable(ignored, cx);
        }
    }

    /// Read the project's files off the UI thread.
    fn read_mentionable(&mut self, ignored: Ignored, cx: &mut Context<Self>) {
        self.mentions.files = FileList::Finding;
        self.mentions.read_with = Some(ignored);
        self.mentions.stale = false;
        let root = self.root.clone();
        let read = cx.background_executor().spawn(async move {
            let started = Instant::now();
            let listed =
                Project::open(&root).and_then(|project| project.mentionable_paths(ignored));
            (listed, started.elapsed())
        });
        cx.spawn(async move |view, cx| {
            let (listed, took) = read.await;
            let shown = view.update(cx, |view, cx| view.mentionable_read(listed, took, cx));
            if shown.is_err() {
                tracing::debug!(target: "orin::agents", "conversation closed while its files were read");
            }
        })
        .detach();
    }

    fn mentionable_read(
        &mut self,
        listed: Result<Mentionable, ProjectError>,
        took: std::time::Duration,
        cx: &mut Context<Self>,
    ) {
        self.mentions.files = match listed {
            Ok(list) => {
                tracing::debug!(target: "orin::agents", paths = list.paths.len(), cut = list.cut, ?took, "mentionable files listed");
                FileList::Found(Arc::new(list))
            }
            Err(error) => {
                tracing::warn!(target: "orin::agents", %error, "the project's files could not be listed for mentions");
                FileList::Failed(error.to_string())
            }
        };
        cx.notify();
    }
}

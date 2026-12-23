/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:25:39.327500
+ Revised: 	2026/12/23 17:25:39.327500
*/

//! What the list of open projects says of each: its name, what its agents do, and whether one has
//! news. The agents region draws them as rows (`view/project_row.rs`), Mission control and
//! Workbench's agents column as tabs.

use super::{super::AgentList, same_folder};
use crate::{agent_list::AgentTab, agent_view::status_color, shared::SharedAccess, theme};
use gpui::{App, Context};
use orin_agents::{AgentGroup, AgentStatus};
use std::path::{Path, PathBuf};

/// What a project's agents do, the most pressing first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectState {
    /// So many wait for the user.
    NeedsYou(usize),
    Working(usize),
    Ready,
    NoAgents,
    /// Not shown since Orin started: showing it brings its sessions back.
    NotStarted,
}

impl ProjectState {
    fn of(statuses: &[AgentStatus]) -> Self {
        let count = |group| {
            statuses
                .iter()
                .filter(|status| status.group() == group)
                .count()
        };
        match (count(AgentGroup::NeedsYou), count(AgentGroup::Working)) {
            _ if statuses.is_empty() => Self::NoAgents,
            (0, 0) => Self::Ready,
            (0, working) => Self::Working(working),
            (waiting, _) => Self::NeedsYou(waiting),
        }
    }

    /// The state in words.
    pub fn label(self) -> String {
        match self {
            Self::NeedsYou(1) => "Needs you".to_owned(),
            Self::NeedsYou(count) => format!("{count} need you"),
            Self::Working(count) => format!("{count} working"),
            Self::Ready => "Ready".to_owned(),
            Self::NoAgents => "No agents".to_owned(),
            Self::NotStarted => "Not started".to_owned(),
        }
    }

    /// Its dot's colour, the sessions' own for the same state.
    pub fn color(self) -> u32 {
        match self {
            Self::NeedsYou(_) => theme::colors().warning,
            Self::Working(_) => status_color(AgentStatus::Working),
            Self::Ready => status_color(AgentStatus::Ready),
            Self::NoAgents | Self::NotStarted => theme::colors().muted,
        }
    }
}

/// An open project as listed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectRow {
    pub path: PathBuf,
    /// The folder's name, with its parent's when another open project has the same.
    pub name: String,
    pub state: ProjectState,
    /// A session of it has news the user hasn't seen.
    pub unread: bool,
    /// It is the project shown.
    pub shown: bool,
}

fn last_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// `path`'s name among `all`: with its parent folder when another has the same last name.
fn name_among(path: &Path, all: &[&Path]) -> String {
    let name = last_name(path);
    let shared = all
        .iter()
        .any(|other| *other != path && last_name(other) == name);
    match path.parent().filter(|_| shared) {
        Some(parent) => format!("{name} · {}", last_name(parent)),
        None => name,
    }
}

fn statuses_of(tabs: &[AgentTab], cx: &App) -> Vec<AgentStatus> {
    tabs.iter()
        .map(|tab| tab.view.read(cx).snapshot.status)
        .collect()
}

impl AgentList {
    /// The open projects in the order they were opened; none while fewer than two are open, when
    /// there is nothing to choose between.
    pub fn project_rows(&self, cx: &App) -> Vec<ProjectRow> {
        let open = &self.settings(cx).open_projects;
        if open.len() < 2 {
            return Vec::new();
        }
        let paths: Vec<&Path> = open.iter().map(|project| project.path.as_path()).collect();
        paths
            .iter()
            .map(|path| self.project_row_at(path, &paths, cx))
            .collect()
    }

    fn project_row_at(&self, path: &Path, all: &[&Path], cx: &App) -> ProjectRow {
        let shown = self
            .folder
            .as_ref()
            .is_some_and(|folder| same_folder(&folder.root, path));
        let aside = self.aside.iter().find(|project| project.is_at(path));
        let (state, unread) = match aside {
            _ if shown => (ProjectState::of(&self.statuses(cx)), self.unread.any()),
            Some(project) => (
                ProjectState::of(&statuses_of(&project.tabs, cx)),
                project.unread.any(),
            ),
            None => (ProjectState::NotStarted, false),
        };
        ProjectRow {
            path: path.to_owned(),
            name: name_among(path, all),
            state,
            unread,
            shown,
        }
    }

    /// Redraw when what the open projects' rows say has changed.
    pub(in crate::agent_list) fn follow_rows(&mut self, cx: &mut Context<Self>) {
        let rows = self.project_rows(cx);
        if rows != self.rows {
            self.rows = rows;
            cx.notify();
        }
    }

    /// The first project after the one shown, going round, with an agent that needs the user; its
    /// session that does is the one it will show.
    pub fn next_project_needing_you(&mut self, cx: &App) -> Option<PathBuf> {
        let rows = self.project_rows(cx);
        let shown = rows.iter().position(|row| row.shown).unwrap_or_default();
        let next = (1..rows.len())
            .map(|step| &rows[(shown + step) % rows.len()])
            .find(|row| matches!(row.state, ProjectState::NeedsYou(_)))?;
        let project = self
            .aside
            .iter_mut()
            .find(|project| project.is_at(&next.path))?;
        let statuses = statuses_of(&project.tabs, cx);
        project.selected = super::super::order::next_needing_you(&statuses, None)?;
        Some(next.path.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use AgentStatus::{Ready, Stopped, WaitingPermission, Working};

    #[test]
    fn unit_a_project_says_what_presses_most() {
        let said = |statuses: &[AgentStatus]| ProjectState::of(statuses).label();
        assert_eq!(said(&[]), "No agents");
        assert_eq!(said(&[Ready, Stopped]), "Ready");
        assert_eq!(said(&[Ready, Working, Working]), "2 working");
        assert_eq!(said(&[Working, WaitingPermission]), "Needs you");
        assert_eq!(said(&[WaitingPermission, WaitingPermission]), "2 need you");
        assert_eq!(ProjectState::NotStarted.label(), "Not started");
    }

    #[test]
    fn unit_projects_of_the_same_name_are_told_apart_by_their_parent() {
        let (one, two) = (Path::new("/work/orin/web"), Path::new("/work/renar/web"));
        let other = Path::new("/work/flux");
        let all = [one, two, other];
        assert_eq!(name_among(one, &all), "web · orin");
        assert_eq!(name_among(two, &all), "web · renar");
        assert_eq!(name_among(other, &all), "flux");
    }
}

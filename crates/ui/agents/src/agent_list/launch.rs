/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 04:53:37.362519
+ Revised: 	2026/12/27 04:03:59.359072
*/

//! Whether an agent can start now, and if not, why, in words for its greyed-out button: in the
//! open project, or as a chat, which needs no project.

use super::{AgentList, MAX_AGENT_SESSIONS, ProjectLoad, not_installed};
use crate::{shared::SharedAccess, shell_data::Workplace, texts::launch as texts};
use gpui::App;
use orin_agents::{Launch, Provider};

/// Whether a session to start works in the open project or in a chat's own folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Project,
    Chat,
}

impl From<&Workplace> for Kind {
    fn from(place: &Workplace) -> Self {
        match place {
            Workplace::Project(_) => Self::Project,
            Workplace::Chat(_) => Self::Chat,
        }
    }
}

impl AgentList {
    /// How `provider` starts: on the tool search path, with the variables and wrapper Settings ›
    /// Agents › Launch gives it; a variable whose name isn't usable is left out.
    pub(super) fn launch_settings(&self, provider: Provider, cx: &App) -> Launch {
        let settings = &self.shared().read(cx).settings;
        let chosen = settings.agent_launch.get(provider.id());
        Launch {
            tool_path: self.environment.path.clone(),
            env: chosen
                .map(|launch| {
                    launch
                        .usable()
                        .map(|(name, value)| (name.to_owned(), value.to_owned()))
                        .collect()
                })
                .unwrap_or_default(),
            wrapper: chosen.and_then(|launch| launch.wrapper.clone()),
        }
    }

    pub fn can_launch(&self, provider: Provider, cx: &App) -> bool {
        self.launch_block(provider, cx).is_none()
    }

    /// Why `provider` can't start in the project now, in words for its greyed-out button; `None`
    /// when it can.
    pub fn launch_block(&self, provider: Provider, cx: &App) -> Option<String> {
        self.start_block(provider, Kind::Project, cx)
            .or_else(|| self.limit_block())
    }

    /// Why a chat can't start now; `None` when it can. No project is needed, only an engine, room
    /// among the sessions, and a folder to keep it in.
    pub fn chat_block(&self, cx: &App) -> Option<String> {
        let Some(engine) = self.orin_engine(cx) else {
            return Some(texts::no_engine().to_owned());
        };
        let no_folder = self
            .chats_root()
            .is_none()
            .then(|| texts::no_chats_folder().to_owned());
        self.start_block(engine, Kind::Chat, cx)
            .or_else(|| self.limit_block())
            .or(no_folder)
    }

    /// While the sign-ins are being checked, an unchecked engine would count as ready, so a start
    /// in the first second after launch could pick one that is signed out.
    pub(super) fn checking_sign_ins(&self, provider: Provider) -> bool {
        self.accounts.is_none() && self.accounts_checking && !self.stands_in(provider)
    }

    /// Why no other session can be added: the most are open.
    fn limit_block(&self) -> Option<String> {
        (self.agents.len() >= MAX_AGENT_SESSIONS).then(|| texts::too_many(MAX_AGENT_SESSIONS))
    }

    /// Why `provider` can't start a session of `kind` now, whatever the number of sessions: one
    /// that replaces another doesn't add to them. Only a project's session needs the project.
    pub(super) fn start_block(&self, provider: Provider, kind: Kind, cx: &App) -> Option<String> {
        let project = kind == Kind::Project;
        let blocks = [
            (!self.installed(provider), not_installed(provider)),
            (self.closing(cx), texts::closing().to_owned()),
            (
                project && self.folder.is_none(),
                texts::open_project_first().to_owned(),
            ),
            (
                project && self.load == ProjectLoad::Loading,
                texts::project_opening().to_owned(),
            ),
            (self.launching, texts::starting_another().to_owned()),
        ];
        blocks
            .into_iter()
            .find_map(|(blocked, reason)| blocked.then_some(reason))
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 04:53:37.362519
+ Revised: 	2026/12/09 21:36:36.067073
*/

//! Whether an agent can start now, and if not, why, in words for its greyed-out button: in the
//! open project, or as a chat, which needs no project.

use super::{AgentList, MAX_AGENT_SESSIONS, NO_ENGINE, ProjectLoad, not_installed};
use crate::{shared::SharedAccess, shell_data::Workplace};
use gpui::App;
use orin_agents::{Launch, Provider};

/// Why nothing starts for the moment after launch, while the sign-ins are checked.
pub const CHECKING_SIGN_INS: &str = "Checking which agents are signed in";

/// Why a chat can't start when Orin has no data folder to keep it in.
pub const NO_CHATS_FOLDER: &str = "Orin could not find its data folder to keep chats in";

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
            return Some(NO_ENGINE.to_owned());
        };
        let no_folder = self
            .chats_root()
            .is_none()
            .then(|| NO_CHATS_FOLDER.to_owned());
        self.start_block(engine, Kind::Chat, cx)
            .or_else(|| self.limit_block())
            .or(no_folder)
    }

    /// While the sign-ins are being checked, an unchecked engine would count as ready, so a start
    /// in the first second after launch could pick one that is signed out.
    fn checking_sign_ins(&self, provider: Provider) -> bool {
        self.accounts.is_none() && self.accounts_checking && !self.stands_in(provider)
    }

    /// Why no other session can be added: the most are open.
    fn limit_block(&self) -> Option<String> {
        (self.agents.len() >= MAX_AGENT_SESSIONS).then(|| {
            format!("{MAX_AGENT_SESSIONS} agents are open, the most at once. Close one first")
        })
    }

    /// Why `provider` can't start a session of `kind` now, whatever the number of sessions: one
    /// that replaces another doesn't add to them. Only a project's session needs the project.
    pub(super) fn start_block(&self, provider: Provider, kind: Kind, cx: &App) -> Option<String> {
        let project = kind == Kind::Project;
        let blocks = [
            (!self.installed(provider), not_installed(provider)),
            (self.closing(cx), "Orin is closing".to_owned()),
            (
                project && self.folder.is_none(),
                "Open a project first".to_owned(),
            ),
            (
                project && self.load == ProjectLoad::Loading,
                "The project is still opening".to_owned(),
            ),
            (self.launching, "Another agent is starting".to_owned()),
            (
                self.checking_sign_ins(provider),
                CHECKING_SIGN_INS.to_owned(),
            ),
        ];
        blocks
            .into_iter()
            .find_map(|(blocked, reason)| blocked.then_some(reason))
    }
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 20:07:30.164359
//+ Revised: 	2026/11/18 20:07:30.164359
// -----------------------------------------------------------------------------

//! Page objects: the rendered window's pages and regions, as a person sees them. Each finds its
//! controls, clicks, types and waits through the [`AppDriver`], and hands back the state it waited
//! for; none of them asserts, so every check stays in the test that reads it.
//!
//! Reached from the driver, one region at a time: `app.settings().choose_theme("light")?`.

use super::driver::AppDriver;

pub mod accounts;
#[cfg(feature = "agent-fixture")]
pub mod agents;
pub mod editor;
pub mod explorer;
pub mod settings;
pub mod title_bar;
pub mod updates;
pub mod viewer;
pub mod welcome;
pub mod workspace;

#[cfg(feature = "agent-fixture")]
use agents::Agents;
use {
    accounts::Accounts, editor::Editor, explorer::Explorer, settings::Settings,
    title_bar::TitleBar, updates::Updates, viewer::Viewer, welcome::Welcome, workspace::Workspace,
};

impl AppDriver {
    pub fn accounts(&mut self) -> Accounts<'_> {
        Accounts { app: self }
    }

    #[cfg(feature = "agent-fixture")]
    pub fn agents(&mut self) -> Agents<'_> {
        Agents { app: self }
    }

    pub fn editor(&mut self) -> Editor<'_> {
        Editor { app: self }
    }

    pub fn explorer(&mut self) -> Explorer<'_> {
        Explorer { app: self }
    }

    pub fn settings(&mut self) -> Settings<'_> {
        Settings { app: self }
    }

    pub fn title_bar(&mut self) -> TitleBar<'_> {
        TitleBar { app: self }
    }

    pub fn updates(&mut self) -> Updates<'_> {
        Updates { app: self }
    }

    pub fn viewer(&mut self) -> Viewer<'_> {
        Viewer { app: self }
    }

    pub fn welcome(&mut self) -> Welcome<'_> {
        Welcome { app: self }
    }

    pub fn workspace(&mut self) -> Workspace<'_> {
        Workspace { app: self }
    }
}

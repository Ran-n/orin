// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:20.355820
//+ Revised: 	2026/11/24 04:30:09.423927
// -----------------------------------------------------------------------------

//! How the window is laid out: which layout, each layout's own regions, and the terminal.
//!
//! Widths are logical pixels. Values read from disk are clamped into their limits by
//! [`Layout::normalize`] rather than refused, so a hand-edited file still opens.

use super::{
    arrangement::{Arrangement, TerminalState, clamp_logged},
    mission::MissionLayout,
    region::WidthLimits,
    review_pane::ReviewPane,
    supervisor::SupervisorLayout,
    workbench::WorkbenchLayout,
};
use serde::{Deserialize, Serialize};

/// The layouts Orin offers.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LayoutKind {
    #[default]
    Supervisor,
    Workbench,
    MissionControl,
}

impl LayoutKind {
    pub const ALL: [Self; 3] = [Self::Supervisor, Self::Workbench, Self::MissionControl];

    pub fn key(self) -> &'static str {
        match self {
            Self::Supervisor => "supervisor",
            Self::Workbench => "workbench",
            Self::MissionControl => "mission",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Supervisor => "Supervisor",
            Self::Workbench => "Workbench",
            Self::MissionControl => "Mission control",
        }
    }

    /// One line saying what the layout is for, under its card.
    pub fn summary(self) -> &'static str {
        match self {
            Self::Supervisor => "Agents, conversation and review side by side",
            Self::Workbench => {
                "Explorer, split editors, an agent column and a terminal, like VS Code"
            }
            Self::MissionControl => "Every agent as a live tile",
        }
    }
}

pub const TERMINAL_HEIGHT: f32 = 240.0;
pub const MIN_TERMINAL_HEIGHT: f32 = 120.0;
/// The tallest a saved drawer may be; the window limits it further (70 % of its height).
pub const MAX_TERMINAL_HEIGHT: f32 = 4_000.0;
const TERMINAL_HEIGHTS: WidthLimits = WidthLimits {
    default: TERMINAL_HEIGHT,
    min: MIN_TERMINAL_HEIGHT,
    max: MAX_TERMINAL_HEIGHT,
};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Layout {
    #[serde(deserialize_with = "super::lenient::known")]
    pub kind: LayoutKind,
    pub supervisor: SupervisorLayout,
    pub workbench: WorkbenchLayout,
    pub mission: MissionLayout,
    /// The terminal is shown: the drawer is open, or its column is visible.
    pub terminal_open: bool,
    pub terminal_height: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            kind: LayoutKind::Supervisor,
            supervisor: SupervisorLayout::default(),
            workbench: WorkbenchLayout::default(),
            mission: MissionLayout::default(),
            terminal_open: false,
            terminal_height: TERMINAL_HEIGHT,
        }
    }
}

impl Layout {
    /// The chosen layout's regions. This is the one place a layout is picked by its kind.
    pub fn arrangement(&self) -> &dyn Arrangement {
        match self.kind {
            LayoutKind::Supervisor => &self.supervisor,
            LayoutKind::Workbench => &self.workbench,
            LayoutKind::MissionControl => &self.mission,
        }
    }

    pub fn arrangement_mut(&mut self) -> &mut dyn Arrangement {
        match self.kind {
            LayoutKind::Supervisor => &mut self.supervisor,
            LayoutKind::Workbench => &mut self.workbench,
            LayoutKind::MissionControl => &mut self.mission,
        }
    }

    /// Whether the terminal is shown, in its drawer or its column.
    pub fn terminal_state(&self) -> TerminalState {
        if self.terminal_open {
            TerminalState::Open
        } else {
            TerminalState::Closed
        }
    }

    /// The chosen layout's review, when it has one.
    pub fn review_pane(&self) -> Option<&ReviewPane> {
        self.arrangement().review_pane()
    }

    pub fn review_pane_mut(&mut self) -> Option<&mut ReviewPane> {
        self.arrangement_mut().review_pane_mut()
    }

    /// Put the chosen layout's sizes, order and options back to their defaults; the other
    /// layouts keep theirs, and open files stay open.
    pub fn reset_current(&mut self) {
        match self.kind {
            LayoutKind::Supervisor => self.supervisor = SupervisorLayout::default(),
            LayoutKind::Workbench => {
                // The open files are the user's work, not a size or an option.
                let groups = std::mem::take(&mut self.workbench.groups);
                self.workbench = WorkbenchLayout {
                    groups,
                    ..WorkbenchLayout::default()
                };
            }
            LayoutKind::MissionControl => {
                // The open tab is this run's, not a saved choice.
                let showing_agent = self.mission.showing_agent;
                self.mission = MissionLayout {
                    showing_agent,
                    ..MissionLayout::default()
                };
            }
        }
        self.terminal_height = TERMINAL_HEIGHT;
    }

    /// Put every layout's widths, the drawer height and any incomplete order within their
    /// limits; each repair is logged.
    pub fn normalize(&mut self) {
        self.supervisor.normalize();
        self.workbench.normalize();
        self.mission.normalize();
        self.mission.normalize_reviews();
        self.terminal_height =
            clamp_logged(self.terminal_height, TERMINAL_HEIGHTS, "terminal height");
    }

    /// True when every layout is valid and the drawer height is within its limits.
    pub fn is_valid(&self) -> bool {
        self.supervisor.is_valid()
            && self.workbench.is_valid()
            && self.mission.is_valid()
            && self.mission.reviews_are_valid()
            && (MIN_TERMINAL_HEIGHT..=MAX_TERMINAL_HEIGHT).contains(&self.terminal_height)
    }
}

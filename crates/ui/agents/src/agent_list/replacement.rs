/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:34.571478
+ Revised: 	2026/12/02 16:35:28.306366
*/

//! A session waiting for its place to be taken by one starting on another engine: before the
//! first message the new one takes its place and unsent text, after it the conversation moves.
//!
//! Doesn't own: starting the new session (`restart.rs`, `carry.rs`).

use super::preferences::Remembered;
use crate::{agent_view::SwitchTarget, shell_data::Workplace};
use gpui::EntityId;
use orin_agents::Provider;

/// What the session starting on the other engine does with the one it replaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Replaces {
    /// Takes its place and its unsent text: nothing had been said.
    Restart,
    /// Is given its conversation, then takes its place in the same tab.
    CarryOver,
}

/// A session waiting for its place to be taken by one starting on another engine, in the same
/// place.
pub(super) struct Replacement {
    pub(super) view: EntityId,
    pub(super) provider: Provider,
    pub(super) place: Workplace,
    pub(super) model: Remembered,
    pub(super) how: Replaces,
}

impl Replacement {
    /// The conversation shown as `view`, working in `place`, waits to move to `target`.
    pub(super) fn carrying(view: EntityId, target: &SwitchTarget, place: Workplace) -> Self {
        Self {
            view,
            provider: target.engine,
            place,
            model: Remembered {
                option: target.option.clone(),
                value: target.value.clone(),
            },
            how: Replaces::CarryOver,
        }
    }

    /// Whether a session just started on `provider` in `place` is the one a conversation waits
    /// for.
    pub(super) fn carries_to(&self, (provider, place): (Provider, &Workplace)) -> bool {
        self.how == Replaces::CarryOver && self.takes(provider, place)
    }

    /// Whether a session started on `provider` in `place` is the one this waits for.
    pub(super) fn takes(&self, provider: Provider, place: &Workplace) -> bool {
        self.provider == provider && self.place == *place
    }

    /// The view of the session to be replaced.
    pub(super) fn view(&self) -> EntityId {
        self.view
    }

    /// The model the new session is to use.
    pub(super) fn model(&self) -> &Remembered {
        &self.model
    }
}

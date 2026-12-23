/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:34.821389
+ Revised: 	2026/12/23 17:25:52.670281
*/

//! A session's tab: the conversation view it is shown as, and how the list follows that view.

use super::{AgentList, AgentListEvent, AgentTab, preferences::Preferences, sessions::Started};
use crate::agent_view::save_gate::SavesFirst;
use crate::{
    agent_layout::Greeting,
    agent_view::{AgentAction, AgentView},
    controls::Controls,
    shell_data::Workplace,
};
use gpui::{Context, Entity, prelude::*};
use orin_agents::Provider;
use std::sync::{Arc, Mutex};

impl AgentList {
    /// A tab for the session: its conversation view, which the list follows. A chat's view keeps
    /// its controls apart, since its own window draws them, and is given no project file to send.
    pub(super) fn new_tab(
        &self,
        provider: Provider,
        (place, session): Started,
        cx: &mut Context<Self>,
    ) -> AgentTab {
        let session = Arc::new(Mutex::new(session));
        let (handle, controls) = (session.clone(), self.tab_controls(&place));
        let (setting, choices) = (self.ignored_setting(), self.choices_setting());
        let (meter_from, chat_from) = (self.meter_setting(), self.chat_setting());
        let document = self.open_document().filter(|_| !place.is_chat());
        let root = place.root().to_path_buf();
        let greeting = if place.is_chat() {
            Greeting::Chat
        } else {
            Greeting::Task
        };
        let view = cx.new(|cx| {
            let mut view = AgentView::new(handle, root, controls, cx);
            view.greeting = greeting;
            view.mentions.setting = setting;
            view.context.setting = choices;
            view.meter_from = meter_from;
            view.chat_from = chat_from;
            if !place.is_chat() {
                view.sending.saves_first = SavesFirst::Yes;
            }
            view.context.document = document;
            view
        });
        Self::follow(&view, cx);
        AgentTab {
            provider,
            preferences: Preferences::for_place(&place),
            place,
            view,
            session,
            pending_options: Vec::new(),
            switch: None,
        }
    }

    /// Whether the conversation `view` is apart from the project shown: a chat's, or one of a
    /// project set aside.
    fn is_apart(&self, view: gpui::EntityId) -> bool {
        self.is_chat_view(view) || self.is_aside(view)
    }

    /// The controls a tab's view records into: the main window's, or a chat window's own.
    fn tab_controls(&self, place: &Workplace) -> Controls {
        match place {
            Workplace::Project(_) => self.controls.clone(),
            Workplace::Chat(_) => Controls::default(),
        }
    }

    /// Redraw when the conversation changes, and pass on the files it asks to show and the changes
    /// it asks to undo; a chat has no project, so no file of one to show, and undoes its own.
    fn follow(view: &Entity<AgentView>, cx: &mut Context<Self>) {
        cx.observe(view, |list, view, cx| {
            // Nothing drawn shows a project set aside but its row, which `poll` follows.
            if !list.is_aside(view.entity_id()) {
                cx.notify();
            }
        })
        .detach();
        cx.subscribe(view, |list, view, action, cx| match action {
            AgentAction::RetrySwitch(target) => list.retry_switch(view.entity_id(), target, cx),
            // Neither a chat nor a project set aside has a document open to save first.
            AgentAction::SaveBeforeSend if list.is_apart(view.entity_id()) => {
                view.update(cx, |view, cx| view.saves_done(cx));
            }
            AgentAction::SaveBeforeSend => {
                cx.emit(AgentListEvent::SaveBeforeSend(view.entity_id()))
            }
            // Nor files open in a tab, so nothing can stand in the way of an undo.
            AgentAction::UndoChange(undo) if list.is_apart(view.entity_id()) => {
                view.update(cx, |view, cx| view.undo_change(undo.key.clone(), cx));
            }
            _ if list.is_apart(view.entity_id()) => {
                tracing::debug!(target: "orin::agents", "a file of no project shown was left alone");
            }
            AgentAction::UndoChange(undo) => cx.emit(AgentListEvent::UndoChange {
                session: view.entity_id(),
                undo: undo.clone(),
            }),
            AgentAction::Reverted(path) => cx.emit(AgentListEvent::Reverted(path.clone())),
            AgentAction::OpenFile(path) => cx.emit(AgentListEvent::ReviewChange(path.clone())),
            AgentAction::OpenProjectFile(path) => cx.emit(AgentListEvent::OpenFile(path.clone())),
        })
        .detach();
    }
}

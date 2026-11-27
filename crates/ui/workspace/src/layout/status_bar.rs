// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:42.992847
//+ Revised: 	2026/11/26 19:08:25.573830
// -----------------------------------------------------------------------------

//! The status bar along the bottom of the window.

use crate::shared::SharedAccess;
use crate::{
    assets::Icon,
    controls::{Availability, hint, icon, measured},
    keymap,
    layout::{RowPadding, press_row},
    project_model::GitAnswer,
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, App, Context, Div, Stateful, Window, div, prelude::*, rgb};
use orin_project::GitStatus;
use orin_settings::TerminalState;

const BRANCH_ID: &str = "status-branch";
const LANGUAGE_ID: &str = "status-language";
const RETRY_SAVING_ID: &str = "retry-saving";
const TERMINAL_ID: &str = "status-terminal";
const PLAIN_TEXT: &str = "Plain Text";
const DETACHED: &str = "detached";

/// The bar's row: the state, the git and file items, and the version, along the bottom.
fn bar_row() -> Div {
    let colors = theme::colors();
    theme::row()
        .h(theme::scaled(theme::STATUS_BAR_HEIGHT))
        .flex_shrink_0()
        .px_3()
        .gap_3()
        .bg(rgb(colors.panel))
        .border_t_1()
        .border_color(rgb(colors.border))
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(colors.muted))
}

/// What the terminal item says: what pressing it does now.
fn terminal_tooltip(terminal: TerminalState, cx: &App) -> String {
    match terminal {
        TerminalState::Open => keymap::with_keys("Hide the terminal", "toggle_terminal", cx),
        TerminalState::Closed => keymap::with_keys("Show the terminal", "toggle_terminal", cx),
    }
}

impl Workspace {
    /// Like VS Code's: state on the left; the open file's language mode, sessions, and version
    /// on the right.
    pub(super) fn status_bar(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        bar_row()
            .children(self.git_branch(cx))
            .children(self.git_failed_item(cx))
            .child(self.status(cx))
            .children(self.retry_saving_item(cx))
            .child(self.terminal_item(window, cx))
            .child(div().flex_1())
            .children(self.language(cx).map(|name| self.language_mode(name)))
            .child(self.session_count(cx))
            .child(format!("Orin {}", env!("CARGO_PKG_VERSION")))
            .into_any_element()
    }

    /// The branch, when the project is a Git repository.
    fn git_branch(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        self.project_model
            .read(cx)
            .git
            .as_ref()
            .map(|git| self.branch(git))
    }

    /// The notice that Git status could not be read.
    fn git_failed_item(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        // A read no worker took is asked again, and the Source Control panel says so.
        let failed = self.project_model.read(cx).git_answer == GitAnswer::Failed;
        failed.then(|| {
            div()
                .id("status-git-failed")
                .child("Git status unavailable")
        })
    }

    fn status(&self, cx: &App) -> &'static str {
        if self.closing(cx) {
            "Stopping sessions and saving workspace…"
        } else if self.project_model.read(cx).loading {
            "Opening project…"
        } else if !self.settings_file.writable() {
            "Workspace settings are not being saved"
        } else {
            "Ready"
        }
    }

    /// Stays while nothing is being saved, whether or not the banner that said so was dismissed.
    fn retry_saving_item(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        if self.settings_file.writable() || self.closing(cx) {
            return None;
        }
        let item = div()
            .id(RETRY_SAVING_ID)
            .relative()
            .px_1()
            .rounded(theme::scaled(theme::RADIUS))
            .text_color(rgb(theme::colors().accent))
            .hover(|style| style.bg(rgb(theme::colors().hover)))
            .child("Retry saving")
            .child(measured(
                RETRY_SAVING_ID,
                Availability::Enabled,
                &self.controls,
            ));
        Some(press_row(item, RowPadding::ONE, cx, |view, _, cx| {
            view.retry_saving(cx)
        }))
    }

    fn session_count(&self, cx: &App) -> String {
        match self.agent_list.read(cx).agents.len() {
            1 => "1 agent".to_owned(),
            count => format!("{count} agents"),
        }
    }

    fn branch(&self, git: &GitStatus) -> Stateful<Div> {
        let changed = git.files.len();
        let plural = if changed == 1 { "" } else { "s" };
        theme::row()
            .id(BRANCH_ID)
            .relative()
            .gap_1()
            .child(measured(BRANCH_ID, Availability::Enabled, &self.controls))
            .child(icon(Icon::GitBranch, theme::colors().muted))
            .child(git.branch.clone().unwrap_or_else(|| DETACHED.into()))
            .tooltip(hint(format!("Git branch · {changed} changed file{plural}")))
    }

    /// The open file's language mode; `None` when no file is open.
    fn language(&self, cx: &Context<Self>) -> Option<String> {
        let code = self.active_code(cx).read(cx);
        let editor = code.open_file(cx).and(code.editor.as_ref())?;
        let highlighter = editor.read(cx).highlighter.as_ref();
        Some(highlighter.map_or_else(
            || PLAIN_TEXT.to_owned(),
            |highlighter| highlighter.language().to_owned(),
        ))
    }

    fn language_mode(&self, name: String) -> Stateful<Div> {
        div().id(LANGUAGE_ID).relative().child(name).child(measured(
            LANGUAGE_ID,
            Availability::Enabled,
            &self.controls,
        ))
    }

    /// Opens and closes the terminal, as Ctrl+` does; lit while it is open.
    fn terminal_item(&self, window: &Window, cx: &Context<Self>) -> Stateful<Div> {
        let terminal = if self.terminal_drawn(window, cx) {
            TerminalState::Open
        } else {
            TerminalState::Closed
        };
        let availability = Availability::from(!self.closing(cx));
        let item = self.terminal_row(terminal, availability, cx);
        if !availability.is_enabled() {
            return item;
        }
        let item = item.hover(|style| style.bg(rgb(theme::colors().hover)));
        press_row(item, RowPadding::ONE, cx, |view, window, cx| {
            view.toggle_terminal(window, cx)
        })
    }

    /// The terminal item as drawn: its icon, its name and its tooltip.
    fn terminal_row(
        &self,
        terminal: TerminalState,
        availability: Availability,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let colors = theme::colors();
        let open = terminal == TerminalState::Open;
        theme::row()
            .id(TERMINAL_ID)
            .relative()
            .gap_1()
            .px_1()
            .rounded(theme::scaled(theme::RADIUS))
            .text_color(rgb(if open { colors.text } else { colors.muted }))
            .child(icon(
                Icon::Terminal,
                if open { colors.accent } else { colors.muted },
            ))
            .child("Terminal")
            .child(measured(TERMINAL_ID, availability, &self.controls))
            .tooltip(hint(terminal_tooltip(terminal, cx)))
    }
}

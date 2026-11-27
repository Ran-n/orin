// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:39.175452
//+ Revised: 	2026/11/24 04:40:09.649583
// -----------------------------------------------------------------------------

//! The files an agent changed, each one click from its changes in Code.

use crate::{
    agent_details::shown_path,
    agent_view::{AgentAction, AgentView},
    controls::ControlSpec,
    file_icons::file_icon,
    theme,
};
use gpui::{AnyElement, Context, Div, div, prelude::*, rgb};
use std::path::Path;

/// The most changed files listed as buttons; an agent can touch hundreds.
const MAX_REVIEW_BUTTONS: usize = 24;

/// How many of `total` changed files are left out of the buttons.
fn hidden_buttons(total: usize) -> usize {
    total.saturating_sub(MAX_REVIEW_BUTTONS)
}

fn summary(count: usize) -> String {
    match count {
        1 => "1 changed file · click to review".to_owned(),
        count => format!("{count} changed files · click to review"),
    }
}

/// "N changed files · click to review", above the buttons.
fn count_line(count: usize) -> Div {
    div()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child(summary(count))
}

/// Says how many files are left out of the buttons, and where to find them.
fn more_note(hidden: usize) -> Div {
    div()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child(format!("and {hidden} more in Changes"))
}

impl AgentView {
    /// The files this agent changed, each opening its changes in Code.
    pub fn changed_files(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let files = &self.snapshot.changed_files;
        if files.is_empty() {
            return None;
        }
        let panel = theme::column()
            .flex_shrink_0()
            .gap_1()
            .pt_1()
            .child(count_line(files.len()))
            .child(self.review_buttons(cx));
        Some(panel.into_any_element())
    }

    /// The first `MAX_REVIEW_BUTTONS` files as buttons, then a note on how many are left out.
    fn review_buttons(&self, cx: &Context<Self>) -> Div {
        let files = &self.snapshot.changed_files;
        let hidden = hidden_buttons(files.len());
        theme::row()
            .flex_wrap()
            .gap_1()
            .children(
                files
                    .iter()
                    .take(MAX_REVIEW_BUTTONS)
                    .map(|path| self.review_button(path, cx)),
            )
            .children((hidden > 0).then(|| more_note(hidden)))
    }

    fn review_button(&self, path: &Path, cx: &Context<Self>) -> AnyElement {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let (glyph, _) = file_icon(&name);
        let open = path.to_path_buf();
        ControlSpec::new(
            format!("changed-file-{}", path.display()),
            &self.controls,
            cx,
        )
        .tooltip(format!("Review {}", shown_path(path, &self.root)))
        .icon_text(glyph, name, move |_, _, cx| {
            cx.emit(AgentAction::OpenFile(open.clone()))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_REVIEW_BUTTONS, hidden_buttons, summary};

    #[test]
    fn unit_the_count_line_reads_singular_and_plural() {
        assert_eq!(summary(1), "1 changed file · click to review");
        assert_eq!(summary(3), "3 changed files · click to review");
    }

    #[test]
    fn unit_only_files_beyond_the_button_limit_are_left_out() {
        assert_eq!(hidden_buttons(MAX_REVIEW_BUTTONS), 0);
        assert_eq!(hidden_buttons(MAX_REVIEW_BUTTONS + 1), 1);
        assert_eq!(hidden_buttons(0), 0);
    }
}

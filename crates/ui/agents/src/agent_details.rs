// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/14 01:02:21.096378
//+ Revised: 	2026/11/29 03:04:32.823348
// -----------------------------------------------------------------------------

//! How one tool call or plan step is shown, and what an approval request says it would touch.

mod command;
#[cfg(test)]
mod tests;
pub mod tool_text;
#[cfg(test)]
mod tool_text_tests;

use super::{assets::Icon, controls::icon, theme};
use command::command_text;
use gpui::{AnyElement, Div, div, prelude::*, rgb};
use orin_agents::{PlanEntry, STOPPED, ToolCall};
use std::path::Path;

/// The icon and colour for a tool call's or plan step's status, as ACP names them.
fn status_mark(status: &str) -> (Icon, u32) {
    let colors = theme::colors();
    match status {
        "completed" => (Icon::Check, colors.accent),
        "failed" => (Icon::Error, colors.error),
        "in_progress" => (Icon::Working, colors.walnut),
        _ => (Icon::Pending, colors.faint),
    }
}

/// What a tool call's status means, for its tooltip.
pub fn tool_label(status: &str) -> &'static str {
    match status {
        "completed" => "Done",
        "failed" => "Failed",
        "in_progress" => "Running",
        "pending" => "Waiting",
        STOPPED => "Stopped before it finished",
        _ => "Activity",
    }
}

pub fn plan_row(entry: &PlanEntry) -> AnyElement {
    let (glyph, color) = status_mark(&entry.status);
    theme::row()
        .flex_shrink_0()
        .items_start()
        .gap_2()
        .child(div().pt(theme::scaled(2.)).child(icon(glyph, color)))
        .child(plan_text(entry))
        .into_any_element()
}

/// A plan step's text: muted once it is completed.
fn plan_text(entry: &PlanEntry) -> Div {
    let colors = theme::colors();
    let color = if entry.status == "completed" {
        colors.muted
    } else {
        colors.text
    };
    div()
        .flex_1()
        .min_w_0()
        .whitespace_normal()
        .text_color(rgb(color))
        .child(entry.content.clone())
}

/// The most lines of detail an approval request lists.
const MAX_DETAIL_LINES: usize = 12;
/// The longest a single detail line may be before it is cut.
const MAX_DETAIL_CHARS: usize = 400;

/// `path` as it is shown: relative to the project `root` when inside it, with `/` separators.
/// Agents report absolute paths; the project part is noise beside the file's place in it.
/// Compared as text with `/` between the parts: an agent may spell the folder with the other
/// separator, or without the `\\?\` prefix Orin's root carries on Windows.
pub fn shown_path(path: &Path, root: &Path) -> String {
    let (path, root) = (slashed(path), slashed(root));
    let root = root.trim_end_matches('/');
    let inside = (!root.is_empty())
        .then(|| {
            path.get(..root.len())
                .filter(|head| same_folder(head, root))
        })
        .flatten()
        .and_then(|_| path[root.len()..].strip_prefix('/'))
        .filter(|rest| !rest.is_empty());
    inside.map_or_else(|| path.clone(), str::to_owned)
}

/// Whether two spellings name the same folder: Windows ignores the case of ASCII letters (an agent
/// may write `c:` for `C:`), other systems don't.
fn same_folder(one: &str, other: &str) -> bool {
    if cfg!(windows) {
        one.eq_ignore_ascii_case(other)
    } else {
        one == other
    }
}

/// `path` as text with `/` separators and without Windows' verbatim prefix.
fn slashed(path: &Path) -> String {
    let text = path.to_string_lossy();
    let plain = match text.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => text.strip_prefix(r"\\?\").unwrap_or(&text).to_owned(),
    };
    plain.replace('\\', "/")
}

/// What a tool call would touch, for the person approving it: the command it runs, when the
/// agent names one, then the files it reads or changes. Only what the agent reported; nothing
/// is guessed.
pub fn tool_details(tool: &ToolCall, root: &Path) -> Vec<String> {
    limit_detail_lines(all_details(tool, root))
}

/// How many lines of detail there are in all, of which [`tool_details`] gives only the first.
pub fn detail_count(tool: &ToolCall, root: &Path) -> usize {
    all_details(tool, root).len()
}

fn all_details(tool: &ToolCall, root: &Path) -> Vec<String> {
    let mut lines = command_lines(tool);
    for path in tool.locations.iter().chain(&tool.diff_paths) {
        let line = shown_path(path, root);
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    lines
}

/// The command the agent reports, one `$` line per non-blank line of it; none when it names none.
fn command_lines(tool: &ToolCall) -> Vec<String> {
    let Some(input) = &tool.raw_input else {
        return Vec::new();
    };
    command_text(input)
        .iter()
        .flat_map(|command| command.lines())
        .filter(|line| !line.trim().is_empty())
        .map(|line| format!("$ {line}"))
        .collect()
}

/// The first `MAX_DETAIL_LINES` lines, each cut to `MAX_DETAIL_CHARS`, then a count of the rest.
fn limit_detail_lines(mut lines: Vec<String>) -> Vec<String> {
    let hidden = lines.len().saturating_sub(MAX_DETAIL_LINES);
    lines.truncate(MAX_DETAIL_LINES);
    for line in &mut lines {
        if line.chars().count() > MAX_DETAIL_CHARS {
            *line = line.chars().take(MAX_DETAIL_CHARS).collect::<String>() + "…";
        }
    }
    if hidden > 0 {
        lines.push(format!("… and {hidden} more"));
    }
    lines
}

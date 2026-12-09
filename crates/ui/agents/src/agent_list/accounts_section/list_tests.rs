/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 23:45:17.855896
+ Revised: 	2026/12/02 16:35:27.298835
*/

//! Settings › Accounts' agent accounts, read from where they are drawn: one list whose rows are
//! split by hairlines rather than gaps, under a heading with Check again at its right end.

use super::AccountsSection;
use crate::{
    agent_list::{AgentList, AgentListParts},
    controls::ControlBounds,
    shared::Shared,
};
use gpui::{AppContext, TestAppContext};
use orin_agents::accounts::Environment;
use orin_process::launch::Discovery;
use orin_settings::WorkspaceSettings;

/// The section drawn in a window, and where each of its controls is.
fn drawn(cx: &mut TestAppContext) -> impl Fn(&str) -> ControlBounds {
    let shared = cx.new(|_| Shared::new(WorkspaceSettings::default(), None));
    let (sender, _receiver) = crate::events::channel();
    let agent_list = cx.new(|_| {
        AgentList::new(AgentListParts {
            shared,
            controls: Default::default(),
            sender,
            providers: Vec::new(),
            environment: Environment::current(),
        })
    });
    let (section, cx) =
        cx.add_window_view(|_, cx| AccountsSection::new(agent_list, Discovery::Skipped, cx));
    cx.run_until_parked();
    let controls = section.read_with(cx, |section, _| section.controls.clone());
    move |id| {
        controls
            .borrow()
            .get(id)
            .cloned()
            .unwrap_or_else(|| panic!("{id} is drawn"))
    }
}

#[gpui::test]
fn component_the_agents_are_one_list_split_by_hairlines(cx: &mut TestAppContext) {
    let bounds = drawn(cx);
    let rows = [
        "account-card-claude",
        "account-card-codex",
        "account-card-gemini",
    ]
    .map(&bounds);
    for pair in rows.windows(2) {
        let (above, below) = (&pair[0], &pair[1]);
        let gap = below.y - (above.y + above.height);
        // A row's measured box starts inside its hairline, so only the hairline lies between.
        assert!(
            (0. ..=2.).contains(&gap),
            "{} and {} are {gap} px apart",
            above.id,
            below.id
        );
        assert_eq!(above.x, below.x);
        assert_eq!(above.width, below.width);
    }
}

#[gpui::test]
fn component_check_again_ends_the_heading_above_the_list(cx: &mut TestAppContext) {
    let bounds = drawn(cx);
    let (check, first) = (bounds("account-refresh"), bounds("account-card-claude"));
    assert!(
        check.y + check.height < first.y,
        "Check again is above the list"
    );
    let right = (first.x + first.width) - (check.x + check.width);
    // The list's border (1 px) is all that lies between their right ends.
    assert!(
        right.abs() <= 1.5,
        "Check again ends {right} px from the list's end"
    );
}

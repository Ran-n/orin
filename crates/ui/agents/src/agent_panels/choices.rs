// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 12:53:07.317473
//+ Revised: 	2026/11/25 19:51:03.899650
// -----------------------------------------------------------------------------

//! The buttons of an agent's choices on an approval request, with Decline last, shared by the
//! conversation and the tiles.

use crate::controls::{ControlSpec, Controls, Emphasis};
use gpui::{AnyElement, Context};
use orin_agents::PendingPermission;

/// How an agent names the kinds of choice that let the request go ahead.
const ALLOW_KIND: &str = "allow";

/// The approval request whose choices are drawn, with the ids' `prefix` and where the buttons
/// are recorded for the test driver.
pub struct ChoiceSet<'a> {
    pub request: &'a PendingPermission,
    pub prefix: &'a str,
    pub controls: &'a Controls,
}

/// The agent's choices for the request, then Decline, as buttons whose ids start with the set's
/// prefix. The first way to allow the request is the main action; Decline is always offered.
/// `answer` gets the request id and the chosen option (`None` for Decline), so a conversation and
/// a tile answer alike.
pub fn choice_buttons<V: 'static>(
    set: &ChoiceSet,
    cx: &Context<V>,
    answer: impl Fn(&mut V, &str, Option<&str>, &mut Context<V>) + Clone + 'static,
) -> Vec<AnyElement> {
    let mut choices = option_choices(set, cx, answer.clone());
    choices.push(decline_choice(set, cx, answer));
    choices
}

/// One button per option the agent offered, in the order it offered them.
fn option_choices<V: 'static>(
    set: &ChoiceSet,
    cx: &Context<V>,
    answer: impl Fn(&mut V, &str, Option<&str>, &mut Context<V>) + Clone + 'static,
) -> Vec<AnyElement> {
    (0..set.request.options.len())
        .map(|index| choice_button(set, index, cx, answer.clone()))
        .collect()
}

/// The button for the option at `index`; it is the main action when it is the first allowing one.
fn choice_button<V: 'static>(
    set: &ChoiceSet,
    index: usize,
    cx: &Context<V>,
    answer: impl Fn(&mut V, &str, Option<&str>, &mut Context<V>) + 'static,
) -> AnyElement {
    let request = set.request;
    let option = &request.options[index];
    let (request_id, option_id) = (request.request_id.clone(), option.option_id.clone());
    let emphasis = if first_allow_index(request) == Some(index) {
        Emphasis::Primary
    } else {
        Emphasis::Normal
    };
    let id = format!("{}-{request_id}-{option_id}", set.prefix);
    ControlSpec::new(id, set.controls, cx)
        .single_press()
        .emphasis(emphasis)
        .text(option.name.clone(), move |view, _, cx| {
            answer(view, &request_id, Some(&option_id), cx)
        })
}

/// The position of the first option that lets the request go ahead.
fn first_allow_index(request: &PendingPermission) -> Option<usize> {
    request
        .options
        .iter()
        .position(|option| option.kind.starts_with(ALLOW_KIND))
}

/// Decline, always offered last; it answers the request with no option.
fn decline_choice<V: 'static>(
    set: &ChoiceSet,
    cx: &Context<V>,
    answer: impl Fn(&mut V, &str, Option<&str>, &mut Context<V>) + 'static,
) -> AnyElement {
    let request_id = set.request.request_id.clone();
    ControlSpec::new(
        format!("{}-cancel-{request_id}", set.prefix),
        set.controls,
        cx,
    )
    .single_press()
    .text("Decline", move |view, _, cx| {
        answer(view, &request_id, None, cx)
    })
}

#[cfg(test)]
mod tests {
    use super::first_allow_index;
    use orin_agents::{PendingPermission, PermissionOption};

    fn option(kind: &str) -> PermissionOption {
        PermissionOption {
            option_id: kind.into(),
            name: kind.into(),
            kind: kind.into(),
        }
    }

    fn request(kinds: &[&str]) -> PendingPermission {
        PendingPermission {
            request_id: "request".into(),
            title: "Run a command".into(),
            tool_call_id: "call".into(),
            options: kinds.iter().map(|kind| option(kind)).collect(),
        }
    }

    #[test]
    fn regression_the_primary_choice_is_the_first_one_that_allows() {
        let asked = request(&["reject_once", "allow_once", "allow_always"]);
        assert_eq!(first_allow_index(&asked), Some(1));
    }

    #[test]
    fn unit_a_request_with_no_allowing_choice_has_no_primary_choice() {
        assert_eq!(first_allow_index(&request(&["reject_once"])), None);
        assert_eq!(first_allow_index(&request(&[])), None);
    }
}

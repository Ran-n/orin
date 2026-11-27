// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:32:03.181613
//+ Revised: 	2026/11/25 19:51:03.790571
// -----------------------------------------------------------------------------

//! Which session is shown after another is closed, and the ids agents are saved under.

use super::{provider_id, selected_after_close};
use orin_agents::Provider;

#[test]
fn regression_closing_a_session_keeps_the_shown_one_shown() {
    // Closing one listed above used to show the session after the one being read.
    assert_eq!(selected_after_close(1, 0, 3), 0);
    assert_eq!(selected_after_close(1, 2, 3), 1);
}

#[test]
fn unit_closing_the_shown_session_shows_the_one_in_its_place() {
    assert_eq!(selected_after_close(1, 1, 3), 1);
    assert_eq!(selected_after_close(3, 3, 3), 2, "the last one");
    assert_eq!(selected_after_close(0, 0, 0), 0, "none left");
}

#[test]
fn contract_settings_know_every_agent() {
    assert_eq!(Provider::ALL.map(provider_id), orin_settings::AGENT_IDS);
}

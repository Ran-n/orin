/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:58:21.407505
+ Revised: 	2026/12/27 03:58:21.407505
*/

//! The rendered flows of the languages as test entries: choosing one, and Orin in Galician. Each
//! drives the real app through `rendered`.

use super::rendered::language_flow;
use anyhow::Result;

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_languages_are_listed_with_their_flags() -> Result<()> {
    language_flow::the_languages_are_listed_with_their_flags()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_press_outside_closes_the_languages() -> Result<()> {
    language_flow::a_press_outside_closes_the_languages()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_chosen_language_is_kept() -> Result<()> {
    language_flow::a_chosen_language_is_kept()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_pages_are_in_galician() -> Result<()> {
    language_flow::the_pages_are_in_galician()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn an_offered_update_is_in_galician() -> Result<()> {
    language_flow::an_offered_update_is_in_galician()
}

#[cfg(feature = "agent-fixture")]
#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_agents_are_in_galician() -> Result<()> {
    language_flow::the_agents_are_in_galician()
}

#[cfg(feature = "agent-fixture")]
#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn the_layouts_are_in_galician() -> Result<()> {
    language_flow::the_layouts_are_in_galician()
}

#[cfg(feature = "agent-fixture")]
#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn a_chat_is_in_galician() -> Result<()> {
    language_flow::a_chat_is_in_galician()
}

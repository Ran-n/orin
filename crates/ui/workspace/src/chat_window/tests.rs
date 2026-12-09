/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:35.249399
+ Revised: 	2026/12/02 16:35:31.417096
*/

//! A chat window's title, and when closing it asks first.

use super::{
    closing::{Asking, CloseStep, InUse, close_step},
    title::{CHAT, chat_name, window_title},
};

#[test]
fn unit_a_chat_is_called_chat_until_something_is_said() {
    assert_eq!(chat_name(None), CHAT);
    assert_eq!(chat_name(Some("   ")), CHAT);
    assert_eq!(window_title(None), "Orin — Chat");
}

#[test]
fn unit_the_title_is_the_first_messages_first_forty_characters() {
    assert_eq!(
        window_title(Some("How do I parse JSON in Rust?")),
        "Orin — How do I parse JSON in Rust?"
    );
    let long = "Explain how the borrow checker decides when a reference may outlive its owner";
    let name = chat_name(Some(long));
    assert_eq!(name, "Explain how the borrow checker decides w…");
    assert_eq!(
        name.chars().count(),
        41,
        "forty characters and the ellipsis"
    );
    let forty = "a".repeat(40);
    assert_eq!(chat_name(Some(&forty)), forty, "nothing cut, no ellipsis");
}

#[test]
fn unit_closing_a_chat_in_use_asks_first_and_ends_it_on_the_second_press() {
    assert_eq!(close_step(InUse::No, Asking::Nothing), CloseStep::End);
    assert_eq!(close_step(InUse::Yes, Asking::Nothing), CloseStep::Ask);
    assert_eq!(close_step(InUse::Yes, Asking::ToEnd), CloseStep::End);
}

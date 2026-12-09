// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:58.346499
//+ Revised: 	2026/11/29 23:27:58.346499
// -----------------------------------------------------------------------------

//! The field rules at their edges.

use super::*;

#[test]
fn unit_a_username_is_three_to_thirty_two_characters() {
    assert_eq!(username_problem("ab"), Some("At least 3 characters"));
    assert_eq!(username_problem("abc"), None);
    assert_eq!(username_problem(&"a".repeat(32)), None);
    assert_eq!(
        username_problem(&"a".repeat(33)),
        Some("At most 32 characters")
    );
}

#[test]
fn unit_a_username_starts_with_a_letter_and_holds_only_what_the_service_takes() {
    assert_eq!(username_problem("1abc"), Some("Start with a letter"));
    assert_eq!(username_problem("_abc"), Some("Start with a letter"));
    assert_eq!(
        username_problem("ab c"),
        Some("Only letters, digits, _ and -")
    );
    assert_eq!(
        username_problem("abé"),
        Some("Only letters, digits, _ and -")
    );
    assert_eq!(username_problem("a_b-9"), None);
}

#[test]
fn unit_a_username_is_read_lower_cased() {
    assert_eq!(username_problem("Orin_User"), None);
}

#[test]
fn unit_a_password_is_ten_to_a_hundred_and_twenty_eight_characters() {
    assert_eq!(
        password_problem("123456789", "name"),
        Some("At least 10 characters")
    );
    assert_eq!(password_problem("1234567890", "name"), None);
    assert_eq!(password_problem(&"x".repeat(128), "name"), None);
    assert_eq!(
        password_problem(&"x".repeat(129), "name"),
        Some("At most 128 characters")
    );
    // Characters, not bytes: ten accented letters are enough.
    assert_eq!(password_problem(&"é".repeat(10), "name"), None);
}

#[test]
fn unit_a_password_is_not_the_username() {
    assert_eq!(
        password_problem("orin_user_1", "Orin_User_1"),
        Some("Not the same as the username")
    );
}

#[test]
fn unit_an_entered_password_only_has_to_be_there() {
    assert_eq!(entered_problem(""), Some("Enter the password"));
    assert_eq!(entered_problem("x"), None);
}

#[test]
fn unit_a_recovery_code_is_read_in_any_case_with_or_without_dashes() {
    let dashed = "abcd-efgh-ijkl-mnop-qrst-uvwx-yz23-4567";
    assert_eq!(recovery_code_problem(dashed), None);
    assert_eq!(recovery_code_problem(&dashed.replace('-', " ")), None);
    assert_eq!(normalized_code(dashed).len(), 32);
    assert!(recovery_code_problem("ABCD-EFGH").is_some());
    assert!(recovery_code_problem(&format!("{dashed}A")).is_some());
    assert!(recovery_code_problem(&dashed.replace('a', "!")).is_some());
}

#[test]
fn unit_a_device_name_is_trimmed_cleaned_and_never_empty() {
    assert_eq!(device_name("  Laptop\n"), "Laptop");
    assert_eq!(device_name("\t"), "Orin");
    assert_eq!(device_name(&"d".repeat(80)).chars().count(), 64);
}

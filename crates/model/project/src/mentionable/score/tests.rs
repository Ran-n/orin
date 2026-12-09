// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:51.614736
//+ Revised: 	2026/11/30 05:41:51.614736
// -----------------------------------------------------------------------------

//! The ranking of paths against what is typed after `@`.

use super::*;

fn paths(listed: &[&str]) -> Vec<String> {
    listed.iter().map(|path| (*path).to_owned()).collect()
}

fn names<'a>(listed: &'a [String], ranks: &[usize]) -> Vec<&'a str> {
    ranks.iter().map(|&index| listed[index].as_str()).collect()
}

#[test]
fn unit_a_name_starting_with_the_text_ranks_above_a_path_containing_it() {
    let listed = paths(&["src/oauth/x.rs", "web/AuthService.ts", "auth.js"]);
    let ranks = ranked(&listed, "auth", MAX_RANKED);
    assert_eq!(
        names(&listed, &ranks),
        ["auth.js", "web/AuthService.ts", "src/oauth/x.rs"]
    );
}

#[test]
fn unit_letters_in_order_match() {
    let listed = paths(&["src/app.rs", "README.md"]);
    assert_eq!(
        names(&listed, &ranked(&listed, "sapp", MAX_RANKED)),
        ["src/app.rs"]
    );
    assert!(
        ranked(&listed, "ppas", MAX_RANKED).is_empty(),
        "out of order"
    );
}

#[test]
fn unit_shorter_paths_win_ties() {
    let listed = paths(&["deep/inside/app.rs", "src/app.rs", "app.rs"]);
    let ranks = ranked(&listed, "app", MAX_RANKED);
    assert_eq!(
        names(&listed, &ranks),
        ["app.rs", "src/app.rs", "deep/inside/app.rs"]
    );
}

#[test]
fn unit_folders_match_by_their_own_name_and_by_path() {
    let listed = paths(&["src/components/", "src/components/button.rs", "src/"]);
    let ranks = ranked(&listed, "comp", MAX_RANKED);
    assert_eq!(names(&listed, &ranks)[0], "src/components/");
    let ranks = ranked(&listed, "src/comp", MAX_RANKED);
    assert_eq!(
        names(&listed, &ranks),
        ["src/components/", "src/components/button.rs"]
    );
}

#[test]
fn unit_at_most_the_limit_is_returned() {
    let listed: Vec<String> = (0..200).map(|index| format!("file{index}.rs")).collect();
    assert_eq!(ranked(&listed, "file", MAX_RANKED).len(), 50);
    assert_eq!(
        ranked(&listed, "", MAX_RANKED).len(),
        50,
        "nothing typed lists the shortest"
    );
}

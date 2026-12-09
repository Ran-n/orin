/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:32:28.924808
+ Revised: 	2026/12/02 16:35:23.568946
*/

//! A chat's folder is named for its process and number, made and deleted on demand, and the
//! sweep at the next start deletes only an ended Orin's chats.

use super::*;

#[test]
fn unit_each_new_chat_gets_its_own_numbered_folder_in_this_process_folder() {
    let root = Path::new("data").join("chats");
    let first = new_chat_folder(&root);
    let second = new_chat_folder(&root);
    let process = root.join(format!("orin-{}", std::process::id()));
    assert_eq!(first.parent(), Some(process.as_path()));
    assert_eq!(second.parent(), Some(process.as_path()));
    assert_ne!(first, second, "two chats never share a folder");
    assert_eq!(process_folder(&root), process);
}

#[test]
fn integration_a_chat_folder_is_made_and_deleted_with_what_the_engine_left() {
    let temp = tempfile::tempdir().unwrap();
    let folder = new_chat_folder(temp.path());
    create(&folder).unwrap();
    std::fs::write(folder.join("notes.txt"), b"left by the engine").unwrap();
    remove(&folder).unwrap();
    assert!(!folder.exists());
    remove(&folder).expect("a folder already gone is no error");
}

#[test]
fn integration_the_sweep_deletes_only_the_chats_of_ended_processes() {
    let temp = tempfile::tempdir().unwrap();
    for name in ["orin-20", "orin-21"] {
        std::fs::create_dir_all(temp.path().join(name).join("1")).unwrap();
    }
    let removed = sweep_leftovers_in(temp.path(), |process| process == 21).unwrap();
    assert_eq!(removed, 1);
    assert!(
        !temp.path().join("orin-20").exists(),
        "an ended Orin's chats go"
    );
    assert!(
        temp.path().join("orin-21").exists(),
        "a running Orin's stay"
    );
}

#[test]
fn unit_no_chats_folder_yet_is_nothing_to_sweep() {
    let temp = tempfile::tempdir().unwrap();
    let removed = sweep_leftovers(&temp.path().join("chats")).unwrap();
    assert_eq!(removed, 0);
}

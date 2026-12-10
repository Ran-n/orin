/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:18.295267
+ Revised: 	2026/12/10 00:31:18.295267
*/

//! Which service this build asks, read from the override variable as the running process has it,
//! and where the system keeps the account's picture folder. Only paths are inspected: nothing is
//! read from or written to the user's folders here.

use orin_account::{
    Endpoint, PictureCache,
    endpoint::{Build, DEVELOPMENT},
};

fn named() -> Option<String> {
    std::env::var("ORIN_ACCOUNT_SERVICE").ok()
}

#[test]
fn unit_the_build_asking_is_a_debug_build_under_test_builds() {
    let expected = if cfg!(debug_assertions) {
        Build::Debug
    } else {
        Build::Release
    };
    assert_eq!(Build::current(), expected);
}

#[test]
fn unit_the_running_build_asks_the_service_the_variable_names() {
    let named = named();
    assert_eq!(
        Endpoint::current(),
        Endpoint::for_build(Build::current(), named.as_deref())
    );
    assert_eq!(
        Endpoint::for_test_driver(),
        Endpoint::for_driver(Build::current(), named.as_deref())
    );
    if named.is_none() && Build::current() == Build::Debug {
        assert_eq!(Endpoint::current().url, DEVELOPMENT);
    }
}

#[test]
fn unit_the_picture_folder_is_the_account_folder_of_the_system_cache() {
    if let Some(cache) = PictureCache::system() {
        assert!(cache.folder().ends_with("account"));
    }
}

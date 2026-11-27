// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:59:20.037569
//+ Revised: 	2026/11/25 19:50:50.936094
// -----------------------------------------------------------------------------

//! `.env.example` lists every `ORIN_*` variable the code reads, and no other.
//!
//! The variables that only pass between a test and the process it starts are not for a person to
//! set, so they are left out.

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

/// Between a test and the process it starts.
const PRIVATE: [&str; 3] = [
    "ORIN_ACP_FIXTURE_",
    "ORIN_TEST_INSTALL_",
    "ORIN_TEST_PROXIED_",
];
/// How a variable is read: directly, or through a constant that names it.
const READS: [&str; 5] = [
    "var(\"",
    "var_os(\"",
    "option_env!(\"",
    "_VARIABLE: &str = \"",
    "_ENV: &str = \"",
];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository")
}

/// Every `.rs` file under `folder`.
fn sources(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).expect("a readable folder") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            found.extend(sources(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    found
}

/// The `ORIN_*` name `text` starts with, if it does.
fn leading_name(text: &str) -> Option<&str> {
    let end = text
        .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
        .unwrap_or(text.len());
    Some(&text[..end]).filter(|name| name.starts_with("ORIN_"))
}

/// The variables `code` reads.
fn variables_read(code: &str) -> BTreeSet<String> {
    READS
        .iter()
        .flat_map(|read| code.split(read).skip(1))
        .filter_map(leading_name)
        .map(str::to_owned)
        .collect()
}

/// The variables `.env.example` sets, commented out or not.
fn listed(example: &str) -> BTreeSet<String> {
    example
        .lines()
        .filter_map(|line| {
            let line = line.trim_start_matches(['#', ' ']);
            leading_name(line).filter(|name| line[name.len()..].starts_with('='))
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn contract_env_example_lists_exactly_the_variables_the_code_reads() {
    let mut read = BTreeSet::new();
    for source in sources(&root().join("crates")) {
        read.extend(variables_read(&fs::read_to_string(&source).unwrap()));
    }
    read.retain(|name| !PRIVATE.iter().any(|prefix| name.starts_with(prefix)));
    assert!(read.contains("ORIN_LOG_DIR"), "the code was read: {read:?}");
    let example = fs::read_to_string(root().join(".env.example")).unwrap();
    assert_eq!(
        listed(&example),
        read,
        "left: .env.example, right: the code"
    );
}

#[test]
fn unit_a_variable_is_found_however_it_is_read() {
    let code = concat!(
        "std::env::var(\"ORIN_A\"); var_os(\"ORIN_B\") option_env!(\"ORIN_C\")\n",
        "const X_VARIABLE: &str = \"ORIN_D\"; const Y_ENV: &str = \"ORIN_E\"; var(\"PATH\")",
    );
    let expected = ["ORIN_A", "ORIN_B", "ORIN_C", "ORIN_D", "ORIN_E"];
    assert_eq!(variables_read(code), expected.map(str::to_owned).into());
    let example = "ORIN_A=1\n# ORIN_B=2\n# About ORIN_C, set nowhere.\n";
    assert_eq!(
        listed(example),
        ["ORIN_A", "ORIN_B"].map(str::to_owned).into()
    );
}

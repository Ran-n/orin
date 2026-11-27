// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 19:37:36.761301
//+ Revised: 	2026/11/18 09:50:15.844882
// -----------------------------------------------------------------------------

//! The tree is the approved skeleton (ADR-010): every crate sits in `crates/<layer>/<name>`, is
//! named after it, and depends only the allowed way. `model/` never touches gpui or `ui/`,
//! `platform/` uses no other Orin crate, `tools/` never touches gpui or `ui/`, and `app/` may use
//! everything. Inside `ui/`, each part of the window uses the shared base and never another part;
//! the base uses none of them, and the shell (`ui/workspace`) is the only one that knows them all.

use std::{collections::HashMap, fs, path::Path};

/// The layer folders under `crates/`.
const LAYERS: [&str; 5] = ["app", "model", "ui", "platform", "tools"];
/// The `ui/` crates that are not a part of the window.
const SHARED: &str = "shared";
const SHELL: &str = "workspace";

/// One crate as the tree and its manifest describe it.
struct Crate {
    layer: String,
    folder: String,
    package: String,
    deps: Vec<String>,
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repository")
}

fn crates() -> Vec<Crate> {
    let mut found = Vec::new();
    for layer in fs::read_dir(root().join("crates")).expect("the crates folder") {
        let layer = layer.expect("a layer folder").path();
        for folder in fs::read_dir(&layer).expect("a readable layer") {
            found.push(read_crate(&layer, &folder.expect("a crate folder").path()));
        }
    }
    found
}

fn read_crate(layer: &Path, folder: &Path) -> Crate {
    let text = fs::read_to_string(folder.join("Cargo.toml")).expect("a crate manifest");
    let name = |path: &Path| path.file_name().unwrap().to_string_lossy().into_owned();
    Crate {
        layer: name(layer),
        folder: name(folder),
        package: package_name(&text),
        deps: dependencies(&text),
    }
}

fn package_name(manifest: &str) -> String {
    manifest
        .lines()
        .find_map(|line| line.trim().strip_prefix("name = "))
        .expect("a package name")
        .trim_matches('"')
        .to_owned()
}

/// The package names a manifest depends on (normal, dev and build dependencies).
fn dependencies(manifest: &str) -> Vec<String> {
    let mut section = "";
    let mut names = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            section = line;
        } else if section.contains("dependencies")
            && let Some((name, _)) = line.split_once(['=', '.'])
        {
            names.push(name.trim().to_owned());
        }
    }
    names
}

/// The package a crate in `layer/folder` must be called.
fn expected_package(layer: &str, folder: &str) -> Option<String> {
    match layer {
        "app" => Some("orin".to_owned()).filter(|_| folder == "orin"),
        "ui" => Some(format!("orin-ui-{folder}")),
        "model" | "platform" | "tools" => Some(format!("orin-{folder}")),
        _ => None,
    }
}

/// Whether a crate in `layer` may depend on a crate in `target`.
fn may_use(layer: &str, target: &str) -> bool {
    match layer {
        "app" => true,
        "ui" => matches!(target, "ui" | "model" | "platform"),
        "model" | "tools" => matches!(target, "model" | "platform"),
        _ => false,
    }
}

/// What is wrong with `krate`'s dependencies, given each Orin package's layer.
fn violations(krate: &Crate, layers: &HashMap<String, String>) -> Vec<String> {
    let windowless = matches!(krate.layer.as_str(), "model" | "platform" | "tools");
    let mut wrong = Vec::new();
    for dep in krate.deps.iter().filter(|dep| **dep != krate.package) {
        if windowless && dep.starts_with("gpui") {
            wrong.push(format!("{} uses {dep}", krate.package));
        }
        if let Some(target) = layers.get(dep)
            && !may_use(&krate.layer, target)
        {
            wrong.push(format!(
                "{} ({}) uses {dep} ({target})",
                krate.package, krate.layer
            ));
        }
    }
    wrong
}

/// What is wrong between the window's parts, the shared base and the shell.
fn ui_violations(krate: &Crate) -> Vec<String> {
    let parts: Vec<&String> = krate
        .deps
        .iter()
        .filter(|dep| is_part(dep) && **dep != krate.package)
        .collect();
    match krate.folder.as_str() {
        SHELL => Vec::new(),
        SHARED if !parts.is_empty() => vec![format!("the shared base uses {parts:?}")],
        SHARED => Vec::new(),
        _ if !parts.is_empty() => vec![format!("{} uses another part: {parts:?}", krate.package)],
        _ if !krate.deps.iter().any(|dep| dep == "orin-ui-shared") => {
            vec![format!("{} doesn't build on orin-ui-shared", krate.package)]
        }
        _ => Vec::new(),
    }
}

/// Whether `package` is one part of the window (a `ui/` crate other than the base).
fn is_part(package: &str) -> bool {
    package.starts_with("orin-ui-") && package != "orin-ui-shared"
}

fn layers_of(crates: &[Crate]) -> HashMap<String, String> {
    crates
        .iter()
        .map(|krate| (krate.package.clone(), krate.layer.clone()))
        .collect()
}

/// What is wrong with a crate's place: the layer it is in and the package name its folder implies.
fn layout_violations(crates: &[Crate]) -> Vec<String> {
    crates
        .iter()
        .flat_map(|krate| {
            let mut wrong = Vec::new();
            if !LAYERS.contains(&krate.layer.as_str()) {
                wrong.push(format!("{} is in no layer", krate.folder));
            }
            let expected = expected_package(&krate.layer, &krate.folder);
            if expected.as_deref() != Some(krate.package.as_str()) {
                wrong.push(format!(
                    "crates/{}/{} is named {}, not {expected:?}",
                    krate.layer, krate.folder, krate.package
                ));
            }
            wrong
        })
        .collect()
}

/// The window's parts that the shell does not build (or the shell is missing).
fn shell_gaps(crates: &[Crate]) -> Vec<String> {
    let Some(shell) = crates
        .iter()
        .find(|krate| krate.layer == "ui" && krate.folder == SHELL)
    else {
        return vec!["there is no shell".to_owned()];
    };
    crates
        .iter()
        .filter(|krate| is_part(&krate.package) && krate.folder != SHELL)
        .filter(|part| !shell.deps.contains(&part.package))
        .map(|part| format!("the shell doesn't build {}", part.package))
        .collect()
}

#[test]
fn every_crate_sits_in_a_layer_and_is_named_after_its_folder() {
    let crates = crates();
    assert!(crates.len() >= LAYERS.len(), "the crates were found");
    let wrong = layout_violations(&crates);
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(!root().join("src").exists(), "no crate is left in src/");
}

#[test]
fn every_crate_depends_only_the_allowed_way() {
    let crates = crates();
    let layers = layers_of(&crates);
    let wrong: Vec<String> = crates
        .iter()
        .flat_map(|krate| violations(krate, &layers))
        .chain(
            crates
                .iter()
                .filter(|krate| krate.layer == "ui")
                .flat_map(ui_violations),
        )
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn only_the_shell_knows_every_part_of_the_window() {
    let gaps = shell_gaps(&crates());
    assert!(gaps.is_empty(), "{gaps:#?}");
    assert!(
        !root().join("crates/app/orin/src/desktop").exists(),
        "the window's code lives in orin-ui-workspace, not in orin"
    );
}

/// The rules above, each shown catching a broken tree.
#[path = "component_boundaries/caught.rs"]
mod caught;

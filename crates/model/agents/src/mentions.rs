// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:50.032208
//+ Revised: 	2026/11/30 05:41:50.032208
// -----------------------------------------------------------------------------

//! Files and folders mentioned with `@` in a message: found in its text (`@src/app.rs`, or
//! `@"docs/my notes.md"` for a path with a space), and sent beside it as ACP `resource_link`
//! blocks, which every agent accepts. Links, not the files' text: the agent reads each file itself,
//! as it is now, and a large file doesn't swell the message. A mention may name lines,
//! `@src/app.rs#5-10`, and its link then ends `#L5-10`.

mod selection;

pub use selection::{EmbeddedText, Lines, MAX_SELECTION_BYTES, SelectedLines, split_lines};

use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// A file or folder sent with a message: where it is and what the message called it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceLink {
    /// The `file:///` URL of its absolute path.
    pub uri: String,
    /// The path relative to the project, as mentioned.
    pub name: String,
}

impl ResourceLink {
    /// The ACP content block that carries it.
    pub fn content_block(&self) -> Value {
        json!({"type":"resource_link","uri":self.uri,"name":self.name})
    }
}

/// The paths mentioned in `text`, once each, in the order they first appear. A mention is `@` at
/// the start or after a space or line break, then a path up to the next space, or a quoted path;
/// so `email@host` is none.
pub fn mentioned(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (at, _) in text.match_indices('@') {
        let after_space = text[..at]
            .chars()
            .next_back()
            .is_none_or(char::is_whitespace);
        let Some(path) = after_space.then(|| mention_at(&text[at + 1..])).flatten() else {
            continue;
        };
        if !found.iter().any(|seen| seen == path) {
            found.push(path.to_owned());
        }
    }
    found
}

/// The path of a mention whose `@` comes just before `rest`.
fn mention_at(rest: &str) -> Option<&str> {
    let path = match rest.strip_prefix('"') {
        Some(quoted) => &quoted[..quoted.find('"')?],
        None => rest.split(char::is_whitespace).next()?,
    };
    (!path.is_empty() && !path.contains('\n')).then_some(path)
}

/// A link for each mention in `text` that names a file or folder inside `root`; the rest stay
/// plain text. Two mentions of the same place give one link.
pub fn links(root: &Path, text: &str) -> Vec<ResourceLink> {
    let Some(root) = canonical_root(root) else {
        return Vec::new();
    };
    let mut links: Vec<ResourceLink> = Vec::new();
    for name in mentioned(text) {
        let Some(link) = link_in(&root, &name) else {
            continue;
        };
        if !links.iter().any(|seen| seen.uri == link.uri) {
            links.push(link);
        }
    }
    links
}

/// The link for one path relative to `root` (with a `#5-10` suffix for lines), when it names a
/// file or folder inside it.
pub fn link_to(root: &Path, name: &str) -> Option<ResourceLink> {
    link_in(&canonical_root(root)?, name)
}

fn canonical_root(root: &Path) -> Option<PathBuf> {
    match root.canonicalize() {
        Ok(root) => Some(root),
        Err(error) => {
            tracing::warn!(target: "orin::agents", %error, "the project folder could not be read; mentions are sent as text");
            None
        }
    }
}

/// The link for `name` when it is a file or folder inside `root`, which is canonical. A line
/// suffix becomes the URL's `#L5-10` fragment; the link's name is the path without it.
fn link_in(root: &Path, name: &str) -> Option<ResourceLink> {
    let (name, lines) = split_lines(name);
    let relative = name.trim_end_matches('/');
    if relative.is_empty() {
        return None;
    }
    let path = root.join(relative).canonicalize().ok()?;
    let fragment = lines.map(Lines::fragment).unwrap_or_default();
    path.starts_with(root).then(|| ResourceLink {
        uri: format!("{}{fragment}", file_uri(&path)),
        name: name.to_owned(),
    })
}

/// The `file:` URL of an absolute path, its special characters percent-encoded. A Windows path
/// loses its `\\?\` prefix: `file:///C:/a%20b.rs`, and a share is `file://server/share/…`.
pub fn file_uri(path: &Path) -> String {
    let text = path.to_string_lossy();
    let text = if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text.into_owned()
    };
    let (host, rest) = if let Some(share) = text.strip_prefix("//?/UNC/") {
        ("//", share)
    } else if let Some(local) = text.strip_prefix("//?/") {
        ("///", local)
    } else if let Some(share) = text.strip_prefix("//") {
        ("//", share)
    } else {
        ("///", text.trim_start_matches('/'))
    };
    format!("file:{host}{}", encoded(rest))
}

/// `path` with every byte but the unreserved ones, `/` and `:` percent-encoded.
fn encoded(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/:".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests;

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:09:12.416773
//+ Revised: 	2026/11/26 15:30:44.034295
// -----------------------------------------------------------------------------

//! Where a link in a reply leads. Agents write them in ways a Markdown file doesn't: absolute, as
//! `file://` addresses, and with the line after the path (`src/main.rs:42`).
//!
//! Doesn't own: opening what a link leads to (`agent_layout.rs`).

use orin_markdown::{self as markdown, LinkTarget};
use orin_process::launch::native_path;
use std::path::{Component, Path, PathBuf};

const FILE_SCHEME: &str = "file://";
/// Line and column: `path:42:7`.
const MAX_POSITIONS: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplyLink {
    /// A web or mail address.
    External(String),
    /// A file, relative to the project root.
    File(PathBuf),
    /// A file outside the project, which Orin doesn't open.
    Outside,
    /// An address Orin doesn't open: another scheme, or an escape that can't be read.
    Unopenable,
    /// A place in the reply itself, which needs no opening.
    Here,
}

/// Where `destination` leads, for an agent working in `root`.
pub fn reply_link(root: &Path, destination: &str) -> ReplyLink {
    if destination.is_empty() || destination.starts_with('#') {
        return ReplyLink::Here;
    }
    if let Some(path) = file_address(destination) {
        return file_link(root, path);
    }
    if let Some((drive, rest)) = split_drive(destination) {
        return absolute_link(root, drive, rest);
    }
    let address = without_position(destination);
    match markdown::link_target(Path::new(""), address) {
        // A port, not a line: an address is opened as it was written.
        LinkTarget::External(_) => ReplyLink::External(destination.to_owned()),
        LinkTarget::None | LinkTarget::Outside => ReplyLink::Outside,
        LinkTarget::Unopenable => ReplyLink::Unopenable,
        LinkTarget::File(file) if address.starts_with('/') => rooted_link(root, file),
        LinkTarget::File(file) => ReplyLink::File(file),
    }
}

/// The path of a `file://` address, which is a full one: only a file of the project opens, and
/// nothing else the address could be read as.
fn file_link(root: &Path, path: &str) -> ReplyLink {
    if let Some((drive, rest)) = split_drive(path) {
        return absolute_link(root, drive, rest);
    }
    let address = without_position(path);
    match markdown::link_target(Path::new(""), address) {
        LinkTarget::File(file) if address.starts_with('/') => {
            inside(root, &Path::new("/").join(file)).map_or(ReplyLink::Outside, ReplyLink::File)
        }
        _ => ReplyLink::Outside,
    }
}

/// The path in a `file://` address: `file:///C:/x` is `C:/x`, `file:///home/x` is `/home/x`.
fn file_address(destination: &str) -> Option<&str> {
    let scheme = destination.get(..FILE_SCHEME.len())?;
    if !scheme.eq_ignore_ascii_case(FILE_SCHEME) {
        return None;
    }
    let path = &destination[FILE_SCHEME.len()..];
    let without_slash = path.strip_prefix('/').unwrap_or(path);
    Some(match split_drive(without_slash) {
        Some(_) => without_slash,
        None => path,
    })
}

/// `C:` and what follows it, for a path that starts with a drive.
fn split_drive(path: &str) -> Option<(&str, &str)> {
    let bytes = path.as_bytes();
    let drive = bytes.first()?.is_ascii_alphabetic() && bytes.get(1) == Some(&b':');
    let separated = matches!(bytes.get(2), Some(b'/' | b'\\'));
    (drive && separated).then(|| path.split_at(2))
}

/// The path without the line and column written after it.
fn without_position(path: &str) -> &str {
    let mut end = path.len();
    for _ in 0..MAX_POSITIONS {
        let Some((before, number)) = path[..end].rsplit_once(':') else {
            break;
        };
        if before.is_empty() || !is_position(number) {
            break;
        }
        end = before.len();
    }
    &path[..end]
}

/// `42`, or `42-50` for several lines.
fn is_position(text: &str) -> bool {
    let digit = |byte: u8| byte.is_ascii_digit();
    text.bytes().next().is_some_and(digit) && text.bytes().all(|byte| digit(byte) || byte == b'-')
}

/// A path on a drive, which only a file of the project may name.
fn absolute_link(root: &Path, drive: &str, rest: &str) -> ReplyLink {
    let rooted = format!("/{}", rest.trim_start_matches(['/', '\\']));
    let address = without_position(&rooted);
    let file = match markdown::link_target(Path::new(""), address) {
        LinkTarget::File(file) => file,
        LinkTarget::Unopenable => return ReplyLink::Unopenable,
        _ => return ReplyLink::Outside,
    };
    let full = PathBuf::from(format!("{drive}/")).join(file);
    inside(root, &full).map_or(ReplyLink::Outside, ReplyLink::File)
}

/// A path from `/`: a file of the project by its full path, or one from the project's root, as
/// Markdown files link. One that starts where the project's own full path does is beside it,
/// unless the project has that file: its own top folder may share the name.
fn rooted_link(root: &Path, file: PathBuf) -> ReplyLink {
    let full = Path::new("/").join(&file);
    if let Some(relative) = inside(root, &full) {
        ReplyLink::File(relative)
    } else if shares_first_folder(root, &full) && !root.join(&file).exists() {
        ReplyLink::Outside
    } else {
        ReplyLink::File(file)
    }
}

/// Whether `path` starts in the same top folder as the project's full path.
fn shares_first_folder(root: &Path, path: &Path) -> bool {
    let first = |path: &Path| {
        path.components()
            .find(|part| matches!(part, Component::Normal(_)))
            .map(|part| part.as_os_str().to_owned())
    };
    match (first(&native_path(root)), first(path)) {
        (Some(left), Some(right)) => same_name(&left, &right),
        _ => false,
    }
}

/// `path` relative to `root`, when it is inside it. A path written without its drive is taken
/// to be on the project's.
fn inside(root: &Path, path: &Path) -> Option<PathBuf> {
    let root = native_path(root);
    let has_drive = matches!(path.components().next(), Some(Component::Prefix(_)));
    let root_parts = root
        .components()
        .skip_while(|part| !has_drive && matches!(part, Component::Prefix(_)));
    let mut rest = path.components();
    for part in root_parts {
        if !same_name(part.as_os_str(), rest.next()?.as_os_str()) {
            return None;
        }
    }
    let relative = rest.as_path();
    (!relative.as_os_str().is_empty()).then(|| relative.to_path_buf())
}

/// Windows doesn't tell names apart by case, and agents write a drive's letter either way.
fn same_name(left: &std::ffi::OsStr, right: &std::ffi::OsStr) -> bool {
    if cfg!(windows) {
        left.eq_ignore_ascii_case(right)
    } else {
        left == right
    }
}

#[cfg(test)]
mod tests;

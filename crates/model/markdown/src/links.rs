// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:43.268239
//+ Revised: 	2026/11/26 15:30:43.136351
// -----------------------------------------------------------------------------

//! Where a link in a Markdown file leads.

use std::path::{Component, Path, PathBuf};

/// Address schemes the system opens.
const EXTERNAL_SCHEMES: [&str; 3] = ["http://", "https://", "mailto:"];
/// The parts of a destination after its path: an anchor or a query.
const PATH_END: [char; 2] = ['#', '?'];
const ESCAPE: u8 = b'%';
/// Hex digits after the `%` of an escape.
const ESCAPE_DIGITS: usize = 2;

/// Where a link in a previewed file leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkTarget {
    /// A web or mail address, opened by the system.
    External(String),
    /// A project file, relative to the project root, opened in Orin.
    File(PathBuf),
    /// A path that leaves the project, which Orin doesn't open.
    Outside,
    /// An address Orin doesn't open: another scheme, or an escape that can't be read.
    Unopenable,
    /// An anchor in the same file: nothing to open.
    None,
}

/// Resolve `destination` from a link inside `current` (a project-relative file path).
pub fn link_target(current: &Path, destination: &str) -> LinkTarget {
    let lower = destination.to_ascii_lowercase();
    if EXTERNAL_SCHEMES
        .iter()
        .any(|scheme| lower.starts_with(scheme))
    {
        return LinkTarget::External(destination.to_owned());
    }
    let path = destination.split(PATH_END).next().unwrap_or_default();
    if lower.contains("://") || has_scheme(destination) {
        return LinkTarget::Unopenable;
    }
    if path.is_empty() {
        return LinkTarget::None;
    }
    // Links to names with spaces are written `my%20notes.md`, as GitHub renders them.
    let Some(path) = percent_decode(path) else {
        return LinkTarget::Unopenable;
    };
    project_path(current, &path).map_or(LinkTarget::Outside, LinkTarget::File)
}

/// Whether `destination` starts with a URI scheme (RFC 3986: a letter, then letters, digits, `+`,
/// `-` or `.`, then `:`), such as `tel:` or `data:`. A single letter is a Windows drive, not one.
fn has_scheme(destination: &str) -> bool {
    let Some((scheme, _)) = destination.split_once(':') else {
        return false;
    };
    let mut characters = scheme.chars();
    scheme.len() >= 2
        && characters
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic())
        && characters.all(|rest| rest.is_ascii_alphanumeric() || "+-.".contains(rest))
}

/// `path` from a link in `current`, kept inside the project; `None` when it leaves it or
/// names nothing.
fn project_path(current: &Path, path: &str) -> Option<PathBuf> {
    let joined = match path.strip_prefix('/') {
        Some(rooted) => PathBuf::from(rooted),
        None => current.parent().unwrap_or(Path::new("")).join(path),
    };
    let mut resolved = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::Normal(part) => resolved.push(part),
            Component::CurDir => {}
            Component::ParentDir if resolved.pop() => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    (!resolved.as_os_str().is_empty()).then_some(resolved)
}

/// `%XX` escapes decoded to the bytes they stand for; `None` for a broken escape or bytes that
/// aren't UTF-8. A decoded `/` is a separator, as browsers treat it.
fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == ESCAPE {
            let hex = text.get(index + 1..=index + ESCAPE_DIGITS)?;
            // `from_str_radix` would take a sign too.
            if !hex.bytes().all(|digit| digit.is_ascii_hexdigit()) {
                return None;
            }
            decoded.push(u8::from_str_radix(hex, 16).ok()?);
            index += 1 + ESCAPE_DIGITS;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

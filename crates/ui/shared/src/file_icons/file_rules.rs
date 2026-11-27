// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:42.361143
//+ Revised: 	2026/11/17 17:55:45.802017
// -----------------------------------------------------------------------------

//! Which names and extensions make a file which kind.

use super::files::FileKind;

/// Well-known stems: they match the whole name, the part before the first `.`, or a `-` variant
/// (`LICENSE-MIT`).
pub(super) const STEM_RULES: &[(&str, FileKind)] = &[
    ("readme", FileKind::Readme),
    ("license", FileKind::License),
    ("licence", FileKind::License),
    ("copying", FileKind::License),
    ("changelog", FileKind::Changelog),
    ("changes", FileKind::Changelog),
    ("history", FileKind::Changelog),
    ("contributing", FileKind::Contributing),
    ("contributors", FileKind::People),
    ("authors", FileKind::People),
    ("codeowners", FileKind::People),
    ("makefile", FileKind::Build),
    ("justfile", FileKind::Build),
    ("dockerfile", FileKind::Build),
    ("containerfile", FileKind::Build),
];

/// Names that only match exactly.
pub(super) const NAME_RULES: &[(&str, FileKind)] = &[
    (".gitignore", FileKind::Git),
    (".gitattributes", FileKind::Git),
    (".gitmodules", FileKind::Git),
    (".gitkeep", FileKind::Git),
    (".mailmap", FileKind::Git),
    ("package-lock.json", FileKind::Lock),
    ("pnpm-lock.yaml", FileKind::Lock),
    ("npm-shrinkwrap.json", FileKind::Lock),
];

/// Matched on the last extension (`archive.tar.gz` → `gz`); a dotfile's whole name after the dot
/// counts as its extension (`.env` → `env`).
pub(super) const EXTENSION_RULES: &[(&[&str], FileKind)] = &[
    (&["lock"], FileKind::Lock),
    (
        &[
            "rs", "py", "js", "mjs", "cjs", "ts", "tsx", "jsx", "go", "c", "h", "cpp", "cc", "hpp",
            "cs", "java", "kt", "swift", "rb", "php", "lua", "zig", "hs", "dart", "scala", "sql",
        ],
        FileKind::Code,
    ),
    (
        &[
            "html", "htm", "css", "scss", "sass", "less", "vue", "svelte",
        ],
        FileKind::Web,
    ),
    (
        &["sh", "bash", "zsh", "fish", "ps1", "psm1", "bat", "cmd"],
        FileKind::Script,
    ),
    (
        &["md", "markdown", "mdx", "rst", "adoc", "txt", "pdf"],
        FileKind::Document,
    ),
    (
        &[
            "toml",
            "yaml",
            "yml",
            "ini",
            "cfg",
            "conf",
            "env",
            "editorconfig",
            "properties",
        ],
        FileKind::Config,
    ),
    (
        &["json", "jsonc", "json5", "xml", "csv", "tsv"],
        FileKind::Data,
    ),
    (
        &[
            "png", "jpg", "jpeg", "gif", "webp", "svg", "ico", "bmp", "tiff", "avif",
        ],
        FileKind::Image,
    ),
    (
        &["zip", "tar", "gz", "tgz", "xz", "bz2", "7z", "rar", "zst"],
        FileKind::Archive,
    ),
    (
        &["pem", "key", "crt", "cer", "p12", "pfx", "asc", "gpg"],
        FileKind::Secret,
    ),
];

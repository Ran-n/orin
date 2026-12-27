/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:33.344761
+ Revised: 	2026/12/27 03:49:33.344761
*/

//! Why a step of an update failed. Most are the end of a longer sentence, so few start with a capital
//! and none ends with a full stop.

orin_i18n::texts! {
    status(status) { "the server answered {status}", "o servidor respondeu {status}" }
    /// `part` is one of those that follow.
    missing(part) { "the answer was missing {part}", "á resposta fáltalle {part}" }
    part_json { "JSON", "o JSON" }
    part_release_page { "the release page", "a páxina da versión publicada" }
    part_checksum { "the checksum", "a suma de comprobación" }
    part_signature { "the signature", "a sinatura" }
    part_release_key { "the release key", "a clave de publicación" }
    part_trusted_comment { "the trusted comment", "o comentario de confianza" }
    part_secret_key { "the secret key", "a clave secreta" }
    /// `version` is what the release calls itself, quoted.
    not_a_version(version) {
        "{version} is not a version number",
        "{version} non é un número de versión"
    }
    checksum {
        "the download didn't match its checksum",
        "a descarga non coincide coa súa suma de comprobación"
    }
    signature {
        "the download isn't signed with Orin's release key",
        "a descarga non está asinada coa clave de publicación de Orin"
    }
    too_large(limit) {
        "the download is larger than {limit} MiB",
        "a descarga pasa de {limit} MiB"
    }
    cancelled { "the download was cancelled", "cancelouse a descarga" }
    /// `kind` is the system's error in a word or two of English, as in the two below.
    not_saved(kind) {
        "the download couldn't be saved ({kind})",
        "non se puido gardar a descarga ({kind})"
    }
    own_file_not_found(kind) {
        "Orin couldn't find its own file ({kind})",
        "Orin non atopou o seu propio ficheiro ({kind})"
    }
    not_startable(kind) {
        "the download couldn't be made startable ({kind})",
        "non se puido facer executable a descarga ({kind})"
    }
    replaced_meanwhile {
        "this copy of Orin was already updated or moved since it started",
        "esta copia de Orin xa se actualizou ou se moveu desde que se iniciou"
    }
    /// `reason` is one of those below, or the system's own words.
    not_replaced(path, reason) {
        "Orin couldn't replace itself at {path}: {reason}",
        "Orin non se puido substituír en {path}: {reason}"
    }
    no_folder { "it is in no folder", "non está en ningún cartafol" }
    new_version_gone { "the new version isn't there", "a versión nova non está aí" }
    /// The version that was there couldn't be put back: `copy` is where it is.
    copy_kept(reason, copy) {
        "{reason}; a copy of it is at {copy}",
        "{reason}; hai unha copia da versión anterior en {copy}"
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

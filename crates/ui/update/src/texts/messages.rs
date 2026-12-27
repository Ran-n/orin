/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:23.695785
+ Revised: 	2026/12/27 04:09:23.695785
*/

//! Why an update wasn't checked for or installed, and the status line while there is no result.

orin_i18n::texts! {
    checksum(version) {
        "The download of Orin {version} didn't match its checksum, so it wasn't installed.",
        "A descarga de Orin {version} non coincide coa súa suma de comprobación, así que non se instalou."
    }
    signature(version) {
        "The download of Orin {version} isn't signed with Orin's release key, so it wasn't installed.",
        "A descarga de Orin {version} non está asinada coa clave de publicación de Orin, así que non se instalou."
    }
    /// `reason` starts as a sentence does and has no full stop.
    not_replaced(reason, page) {
        "{reason}. Download it from the release page instead: {page}",
        "{reason}. Descárgao desde a páxina da versión publicada: {page}"
    }
    replaced_meanwhile {
        "This copy of Orin was already updated or moved since it started. Close it and start Orin again.",
        "Esta copia de Orin xa se actualizou ou se moveu desde que se iniciou. Péchaa e inicia Orin de novo."
    }
    /// `reason` is the end of a sentence.
    not_downloaded(version, reason, page) {
        "Orin {version} couldn't be downloaded: {reason}. Try again, or download it from {page}",
        "Non se puido descargar Orin {version}: {reason}. Téntao de novo ou descárgao desde {page}"
    }
    no_cache_folder {
        "Orin couldn't find its cache folder to download the update into.",
        "Orin non atopou o seu cartafol de caché para descargar nel a actualización."
    }
    download_not_started {
        "Orin couldn't start downloading the update. Try again.",
        "Orin non puido comezar a descargar a actualización. Téntao de novo."
    }
    check_not_started {
        "Orin couldn't start checking for updates. Try again.",
        "Orin non puido comezar a buscar actualizacións. Téntao de novo."
    }
    /// Both the status line and the button that asked.
    checking { "Checking…", "Comprobando…" }
    /// `checked` is like `14:02`, with its date when that isn't today's.
    not_checked_since_start(checked) {
        "Not checked since Orin started (last check at {checked}).",
        "Sen comprobar desde que se iniciou Orin (última comprobación: {checked})."
    }
    never_checked { "Not checked yet.", "Aínda sen comprobar." }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

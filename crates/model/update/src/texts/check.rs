/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:33.309728
+ Revised: 	2026/12/27 03:49:33.309728
*/

//! The result of the last check, as Settings › Updates and the banner show it.
//!
//! `checked` is when it was made, like `14:02`, with its date when that isn't
//! today's.

orin_i18n::texts! {
    source_build {
        "This copy was built from source. Update it with git pull and a new build.",
        "Esta copia compilouse desde o código fonte. Actualízaa con git pull e unha compilación nova."
    }
    up_to_date(checked) {
        "Orin is up to date (checked {checked}).",
        "Orin está ao día (comprobación: {checked})."
    }
    available(version, checked) {
        "Orin {version} is available (checked {checked}).",
        "Orin {version} está dispoñible (comprobación: {checked})."
    }
    no_build(version) {
        "Orin {version} is out, but has no build for this system yet.",
        "Orin {version} xa saíu, pero aínda non ten compilación para este sistema."
    }
    skipped(version, checked) {
        "Orin {version} is available; you chose to skip it (checked {checked}).",
        "Orin {version} está dispoñible; escolliches saltar esa versión (comprobación: {checked})."
    }
    /// `reasons` are every source's, as `GitHub: …; GitLab: …`.
    failed(reasons) {
        "Couldn't check for updates: {reasons}.",
        "Non se puideron buscar actualizacións: {reasons}."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

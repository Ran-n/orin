/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:32.910245
+ Revised: 	2026/12/27 03:49:32.910245
*/

//! Why Git couldn't do what Orin asked of it.

orin_i18n::texts! {
    /// `reason` is one of those below, or what Git wrote, which is in English.
    failed(reason) { "Git failed: {reason}", "Fallou Git: {reason}" }
    not_installed { "Git isn't installed.", "Git non está instalado." }
    unfinished {
        "Git could not finish. Check the repository and try again.",
        "Git non puido rematar. Comproba o repositorio e téntao de novo."
    }
    not_listed {
        "Git could not list the project's files.",
        "Git non puido listar os ficheiros do proxecto."
    }
    unreadable_filter {
        "A filter in the repository's config has an unreadable name.",
        "Un filtro da configuración do repositorio ten un nome ilexible."
    }
    filtered {
        "This repository's own settings name a Git filter, which Orin doesn't run. Stage the file in Git.",
        "A configuración deste repositorio indica un filtro de Git, e Orin non os executa. Prepara o ficheiro en Git."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

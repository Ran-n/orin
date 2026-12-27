/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:40:23.076796
+ Revised: 	2026/12/27 03:40:23.076796
*/

//! The Markdown view's notes, and the running version as Settings shows it.

orin_i18n::texts! {
    /// In place of an empty file's preview.
    empty_file { "This file is empty.", "Este ficheiro está baleiro." }
    /// Said when a link leads outside the project, which Orin doesn't open.
    link_outside_project {
        "That link leads outside the project, so Orin can't open it.",
        "Esa ligazón leva fóra do proxecto, así que Orin non pode abrila."
    }
    /// Said when a link is an address Orin doesn't open, such as another scheme or a broken escape.
    link_unopenable {
        "Orin can't open this kind of link.",
        "Orin non pode abrir este tipo de ligazón."
    }
    version { "Version", "Versión" }
    about_version {
        "The version of Orin you are running, and which build it is.",
        "A versión de Orin que estás a usar e a súa compilación."
    }
    /// `target` is the system a released build is for, such as `x86_64-pc-windows-msvc`.
    released(version, target) { "Orin {version} · for {target}", "Orin {version} · para {target}" }
    built_from_source(version) {
        "Orin {version} · built from source",
        "Orin {version} · compilado desde o código fonte"
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

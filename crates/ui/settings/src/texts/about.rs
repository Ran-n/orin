/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:20.270400
+ Revised: 	2026/12/27 04:18:10.228812
*/

//! Settings › About.

orin_i18n::texts! {
    /// Under Orin's name; the English is the packages' own description.
    what_orin_is {
        "An agent-first desktop development environment by Breren",
        "Un contorno de desenvolvemento de escritorio centrado nos axentes, de Breren"
    }
    made_by { "Made by", "Feito por" }
    made_by_help {
        "The author, and the company that publishes Orin.",
        "Quen creou Orin e a empresa que o publica."
    }
    made_by_breren { "Made by Breren", "Feito por Breren" }
    license { "License", "Licenza" }
    /// `license` is its name and version.
    license_help(license) {
        "Orin is released under the {license}. The open-source libraries it is built with keep their own licenses; the lock file lists each one.",
        "Orin publícase baixo a {license}. As bibliotecas de código aberto coas que está feito conservan as súas propias licenzas; o ficheiro de bloqueo lístaas todas."
    }
    libraries { "Libraries used", "Bibliotecas usadas" }
    links { "Links", "Ligazóns" }
    links_help {
        "Orin's source, its releases and changes, and where to report a problem.",
        "O código fonte de Orin, as súas versións e cambios, e onde informar dun problema."
    }
    source { "Source code", "Código fonte" }
    releases { "Releases", "Versións publicadas" }
    changelog { "Changelog", "Rexistro de cambios" }
    report { "Report a problem", "Informar dun problema" }
    open_link(url) { "Open {url} in your browser", "Abrir {url} no navegador" }
    log { "Log", "Rexistro" }
    log_help {
        "Orin keeps a log of what it does, never what you type or what agents say. Attach it when you report a problem.",
        "Orin garda un rexistro do que fai, nunca do que escribes nin do que din os axentes. Achégao cando informes dun problema."
    }
    no_log {
        "This run has no log file, because Orin couldn't open one when it started.",
        "Esta vez non hai ficheiro de rexistro, porque Orin non puido abrilo ao iniciarse."
    }
    open_log { "Open log folder", "Abrir o cartafol do rexistro" }
    open_log_help {
        "Show orin.log in your file manager",
        "Amosar orin.log no xestor de ficheiros"
    }
}

#[cfg(test)]
mod description {
    #[test]
    fn unit_the_english_is_the_packages_description() {
        assert_eq!(super::what_orin_is(), env!("CARGO_PKG_DESCRIPTION"));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

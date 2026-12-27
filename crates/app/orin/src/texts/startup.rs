/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:29.386394
+ Revised: 	2026/12/27 04:09:29.386394
*/

//! Why Orin couldn't start: the command line's options and the diagnostics.

orin_i18n::texts! {
    /// The message box's title.
    title { "Orin could not start", "Orin non se puido iniciar" }
    diagnostics(error) {
        "Orin could not configure its diagnostics: {error}",
        "Orin non puido configurar os seus diagnósticos: {error}"
    }
    unknown_option {
        "Unknown option. Run orin --help to see available options.",
        "Opción descoñecida. Executa orin --help para ver as opcións dispoñibles."
    }
    driver_without_settings {
        "The test driver needs an isolated --settings path.",
        "O controlador de probas precisa unha ruta --settings illada."
    }
    no_path {
        "This option needs a file or folder path.",
        "Esta opción precisa a ruta dun ficheiro ou cartafol."
    }
    no_process {
        "This option needs a process number.",
        "Esta opción precisa un número de proceso."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

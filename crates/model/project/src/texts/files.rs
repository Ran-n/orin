/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:32.876385
+ Revised: 	2026/12/27 03:49:32.876385
*/

//! Why a file or folder of the project couldn't be read or saved.

orin_i18n::texts! {
    /// `reason` is mostly the system's, in the system's language.
    io(path, reason) {
        "Project IO failed for {path}: {reason}",
        "Erro ao ler ou gardar {path}: {reason}"
    }
    invalid_path {
        "A project path must be relative and cannot traverse parent directories",
        "As rutas do proxecto teñen que ser relativas e non poden subir a cartafoles superiores"
    }
    outside_root {
        "The requested path escapes the project root",
        "A ruta pedida queda fóra do cartafol do proxecto"
    }
    not_directory {
        "The project root is not a directory",
        "A raíz do proxecto non é un cartafol"
    }
    too_large(limit) {
        "This file exceeds the {limit}-byte viewing limit",
        "Este ficheiro supera o límite de {limit} bytes para velo"
    }
    binary { "This file contains binary data", "Este ficheiro contén datos binarios" }
    encoding { "This file is not valid UTF-8", "Este ficheiro non é UTF-8 válido" }
    conflict {
        "This document changed on disk. Review or reload the latest version before saving",
        "Este documento cambiou no disco. Revisa ou recarga a última versión antes de gardar"
    }
    submodule {
        "This file is in a submodule, whose changes its own repository keeps",
        "Este ficheiro está nun submódulo, que garda os cambios no seu propio repositorio"
    }
    not_text {
        "Only regular text files can be opened",
        "Só se poden abrir ficheiros de texto normais"
    }
    folder_reported {
        "The reported path is a folder, not a file",
        "A ruta indicada é un cartafol, non un ficheiro"
    }
    /// The save stopped half way: the document is gone, and its new text is in the file `kept`. Only
    /// how Windows replaces a file can stop there.
    #[cfg(windows)]
    kept_aside(reason, kept) {
        "{reason}; the new text is kept in {kept}",
        "{reason}; o texto novo queda gardado en {kept}"
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

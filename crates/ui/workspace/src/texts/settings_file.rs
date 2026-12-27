/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:30.776059
+ Revised: 	2026/12/27 04:09:30.776059
*/

//! The settings file that can't be read: said as Orin starts, and again when Retry saving finds it no
//! better.

orin_i18n::texts! {
    /// As Orin starts, as those down to `start_panicked`.
    start_unreadable(error) {
        "The settings file can't be read ({error}). It is kept as it is; changes will not be saved until it can be read.",
        "Non se pode ler o ficheiro de axustes ({error}). Consérvase tal como está; os cambios non se gardarán ata que se poida ler."
    }
    start_no_folder {
        "The settings file has no folder to be kept in. It is kept as it is; changes will not be saved until it can be read.",
        "O ficheiro de axustes non ten cartafol onde gardarse. Consérvase tal como está; os cambios non se gardarán ata que se poida ler."
    }
    start_not_json(error) {
        "The settings file isn't valid JSON ({error}). It is kept as it is; changes will not be saved until it is repaired.",
        "O ficheiro de axustes non é JSON válido ({error}). Consérvase tal como está; os cambios non se gardarán ata que se repare."
    }
    start_wrong_value(value) {
        "The settings file holds a value Orin can't use ({value}). It is kept as it is; changes will not be saved until it is repaired.",
        "O ficheiro de axustes ten un valor que Orin non pode usar ({value}). Consérvase tal como está; os cambios non se gardarán ata que se repare."
    }
    start_other_version {
        "The settings file was written by another version of Orin. It is kept as it is; changes will not be saved until it is repaired.",
        "O ficheiro de axustes escribiuno outra versión de Orin. Consérvase tal como está; os cambios non se gardarán ata que se repare."
    }
    start_panicked {
        "Reading the settings file failed. It is kept as it is; changes will not be saved until it can be read.",
        "Fallou a lectura do ficheiro de axustes. Consérvase tal como está; os cambios non se gardarán ata que se poida ler."
    }

    /// After Retry saving, as those below.
    still_unreadable(error, path) {
        "The settings file still can't be read ({error}). Check that Orin may open {path}, then retry.",
        "Aínda non se pode ler o ficheiro de axustes ({error}). Comproba que Orin pode abrir {path} e téntao de novo."
    }
    still_no_folder(path) {
        "The settings file still has no folder to be kept in. Check that Orin may open {path}, then retry.",
        "O ficheiro de axustes aínda non ten cartafol onde gardarse. Comproba que Orin pode abrir {path} e téntao de novo."
    }
    still_not_json(error, path) {
        "The settings file still isn't valid JSON ({error}). Repair or delete {path}, then retry.",
        "O ficheiro de axustes aínda non é JSON válido ({error}). Repara ou elimina {path} e téntao de novo."
    }
    still_wrong_value(value, path) {
        "The settings file still holds a value Orin can't use ({value}). Repair or delete {path}, then retry.",
        "O ficheiro de axustes aínda ten un valor que Orin non pode usar ({value}). Repara ou elimina {path} e téntao de novo."
    }
    still_other_version(path) {
        "The settings file still was written by another version of Orin. Repair or delete {path}, then retry.",
        "O ficheiro de axustes aínda é o que escribiu outra versión de Orin. Repara ou elimina {path} e téntao de novo."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:30.724375
+ Revised: 	2026/12/27 04:09:30.724375
*/

//! What goes wrong saving a document before a message is sent, or writing the settings, and the copies
//! kept of unsaved text.

orin_i18n::texts! {
    changed_on_disk(file) {
        "{file} changed on disk: save or reload it, then send",
        "{file} cambiou no disco: gárdao ou recárgao e despois envía"
    }
    not_now {
        "The open file couldn't be saved now. Try again in a moment.",
        "Non se puido gardar agora o ficheiro aberto. Téntao de novo nun momento."
    }
    message_waits(error) {
        "The file wasn't saved, so the message waits: {error}",
        "O ficheiro non se gardou, así que a mensaxe agarda: {error}"
    }

    /// The workers that save the settings never started.
    no_workers {
        "The workspace could not start its background work.",
        "O espazo de traballo non puido iniciar o seu traballo en segundo plano."
    }
    save_panicked {
        "Workspace settings could not be saved: something went wrong inside Orin. Retry saving.",
        "Non se puideron gardar os axustes do espazo de traballo: algo fallou dentro de Orin. Tenta gardar de novo."
    }
    read_panicked {
        "The settings file could not be read: something went wrong inside Orin. Retry saving.",
        "Non se puido ler o ficheiro de axustes: algo fallou dentro de Orin. Tenta gardar de novo."
    }
    folder_not_writable {
        "Workspace settings could not be saved. Check that the settings folder is writable.",
        "Non se puideron gardar os axustes do espazo de traballo. Comproba que se pode escribir no cartafol dos axustes."
    }
    value_not_stored(value, path) {
        "Workspace settings could not be saved because of a value Orin can't store ({value}). Change it, or repair {path}, then retry.",
        "Non se puideron gardar os axustes do espazo de traballo por un valor que Orin non pode gardar ({value}). Cámbiao ou repara {path}, e téntao de novo."
    }
    file_not_json(error, path) {
        "Workspace settings could not be saved: the settings file isn't valid JSON ({error}). Repair or delete {path}, then retry.",
        "Non se puideron gardar os axustes do espazo de traballo: o ficheiro de axustes non é JSON válido ({error}). Repara ou elimina {path} e téntao de novo."
    }
    file_of_another_version(path) {
        "Workspace settings could not be saved: the settings file was written by another version of Orin. Repair or delete {path}, then retry.",
        "Non se puideron gardar os axustes do espazo de traballo: o ficheiro de axustes escribiuno outra versión de Orin. Repara ou elimina {path} e téntao de novo."
    }

    kept { "Unsaved text from your last session was kept.", "Conservouse o texto sen gardar da túa última sesión." }
    show_folder { "Show folder", "Amosar o cartafol" }
    kept_unchecked(folder, error) {
        "Orin couldn't check for unsaved text kept at {folder}: {error}",
        "Orin non puido comprobar se hai texto sen gardar en {folder}: {error}"
    }
    dismissal_lost(error) {
        "Orin couldn't remember that you dismissed the notice: {error}",
        "Orin non puido lembrar que agochaches o aviso: {error}"
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:40:22.006014
+ Revised: 	2026/12/27 03:40:22.006014
*/

//! What the Code view says, in every language Orin speaks: what stands in for a file or its diff, and
//! why a change is refused.

orin_i18n::texts! {
    /// "Files" is the listing of that name.
    no_file {
        "Select a file in Files to view or edit it here.",
        "Selecciona un ficheiro en Ficheiros para velo ou editalo aquí."
    }
    /// What the view holds once Git answers that the file has no changes of that kind.
    no_changes { "No changes in this view.", "Non hai cambios nesta vista." }
    loading { "Loading…", "Cargando…" }
    no_staged_changes {
        "This file has no staged changes.",
        "Este ficheiro non ten cambios preparados."
    }
    no_unstaged_changes {
        "This file has no unstaged changes.",
        "Este ficheiro non ten cambios sen preparar."
    }
    read_refused {
        "The workspace is busy. Select the file again.",
        "O espazo de traballo está ocupado. Selecciona o ficheiro de novo."
    }
    reload_refused {
        "The workspace is busy, so the file wasn't reloaded. Reload it again in a moment.",
        "O espazo de traballo está ocupado, así que o ficheiro non se recargou. Recárgao de novo nun momento."
    }
    select_refused {
        "Save the edited file or reload it to discard changes before opening another file.",
        "Garda o ficheiro editado ou recárgao para descartar os cambios antes de abrir outro."
    }
    close_refused {
        "Save the edited file or reload it to discard changes before closing it.",
        "Garda o ficheiro editado ou recárgao para descartar os cambios antes de pechalo."
    }
    move_refused {
        "Save the edited file or reload it to discard changes before this editor shows another file.",
        "Garda o ficheiro editado ou recárgao para descartar os cambios antes de que este editor amose outro."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:40:22.911692
+ Revised: 	2026/12/27 03:40:22.911692
*/

//! The text editor's notices and its find bar.

orin_i18n::texts! {
    edit_too_large {
        "The edit could not be applied. Text must stay within the 1 MiB limit.",
        "Non se puido aplicar a edición. O texto non pode superar o límite de 1 MiB."
    }
    /// The text changed under the edit, so its place is gone.
    edit_out_of_place {
        "The edit could not be applied where the text was selected. Select it again and repeat the edit.",
        "Non se puido aplicar a edición onde estaba seleccionado o texto. Selecciónao de novo e repite a edición."
    }
    /// A save was answered with another text than the one sent.
    diverged {
        "The saved file did not match the open document. Reload it before editing further.",
        "O ficheiro gardado non coincide co documento aberto. Recárgao antes de seguir editando."
    }
    reload_refused {
        "The file could not be reloaded over your edits. They are still here; save them or try again.",
        "Non se puido recargar o ficheiro enriba dos teus cambios. Seguen aquí; gárdaos ou téntao de novo."
    }
    /// The query field, until typed in.
    find { "Find", "Buscar" }
    /// The field of Ctrl+G, until typed in.
    line_number { "Line number", "Número de liña" }
    /// The replacement's field until typed in, and the button that replaces one match.
    replace { "Replace", "Substituír" }
    replace_all { "Replace all", "Substituír todo" }
    previous_match { "Previous match (Shift+Enter)", "Coincidencia anterior (Shift+Enter)" }
    next_match { "Next match (Enter)", "Coincidencia seguinte (Enter)" }
    match_case { "Match case", "Distinguir maiúsculas e minúsculas" }
    close_find { "Close (Esc)", "Pechar (Esc)" }
    no_results { "No results", "Sen resultados" }
    /// Which match is selected, of how many.
    match_of(position, count) { "{position} of {count}", "{position} de {count}" }
    /// How many matches there are, with none selected.
    matches_found(count: number) {
        "{count} found" | "{count} found",
        "{count} atopada" | "{count} atopadas"
    }
    /// Before the field of Ctrl+G.
    go_to_line(lines) { "Go to line (1–{lines})", "Ir á liña (1–{lines})" }
    not_a_line(lines) {
        "Type a line number from 1 to {lines}.",
        "Escribe un número de liña do 1 ao {lines}."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

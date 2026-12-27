/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:30.665431
+ Revised: 	2026/12/27 04:09:30.665431
*/

//! The regions' headers and what they hold while there is nothing to show, and the toggles of the
//! review and the terminal.

orin_i18n::texts! {
    /// The grip at the start of a region's header, and its … button; `region` is its title.
    drag_to_move(region) { "Drag to move {region}", "Arrastra para mover «{region}»" }
    actions(region) { "{region} actions", "Accións de «{region}»" }
    explorer { "Explorer", "Explorador" }
    source_control { "Source control", "Control de versións" }
    conversation { "Conversation", "Conversa" }
    terminal { "Terminal", "Terminal" }
    all_agents { "All agents", "Todos os axentes" }

    /// Beside a session's name while its conversation moves to another engine.
    switching { "Switching…", "Cambiando…" }
    stop { "Stop", "Parar" }
    stop_turn { "Stop the agent's turn", "Parar a quenda do axente" }
    start_shell { "Start shell", "Iniciar o shell" }
    stop_shell { "Stop shell", "Parar o shell" }
    hide_terminal { "Hide the terminal", "Agochar o terminal" }
    show_terminal { "Show the terminal", "Amosar o terminal" }

    refresh { "Refresh", "Actualizar" }
    changes { "Changes", "Cambios" }
    changes_hint { "What the selected agent changed", "O que cambiou o axente seleccionado" }
    files { "Files", "Ficheiros" }
    files_hint { "The project's files", "Os ficheiros do proxecto" }
    review_narrow { "Show the conversation again", "Amosar de novo a conversa" }
    review_wide { "Widen over the conversation", "Alargar sobre a conversa" }
    edit_source { "Edit source", "Editar o código" }
    preview_markdown { "Preview Markdown", "Previsualizar Markdown" }

    /// In place of the files while no folder is open, and the button above it.
    choose_a_folder {
        "Choose the folder your agents will work in.",
        "Escolle o cartafol no que traballarán os teus axentes."
    }
    open_project { "Open project", "Abrir proxecto" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

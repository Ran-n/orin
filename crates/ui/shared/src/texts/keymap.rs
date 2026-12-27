/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:40:23.018454
+ Revised: 	2026/12/27 03:40:23.018454
*/

//! What each shortcut does and the headings they are grouped under, as Settings › Keyboard lists
//! them. A shortcut's text has the name the settings file stores it under.

orin_i18n::texts! {
    group_agents { "Agents", "Axentes" }
    group_layout { "Layout", "Disposición" }
    group_review { "Review", "Revisión" }
    group_editor { "Editor", "Editor" }
    group_terminal { "Terminal", "Terminal" }
    group_text_size { "Text size", "Tamaño do texto" }
    group_window { "Window", "Xanela" }

    new_agent { "Start an agent", "Iniciar un axente" }
    new_chat { "Start a chat in its own window", "Iniciar unha conversa na súa propia xanela" }
    next_agent_needing_you {
        "Go to the next agent that needs you",
        "Ir ao seguinte axente que te precisa"
    }
    /// "All agents" is the page of that name.
    show_all_agents { "Show All agents", "Amosar Todos os axentes" }
    reopen_closed_session { "Reopen the closed session", "Abrir de novo a sesión pechada" }
    focus_composer { "Go to the message box and back", "Ir á caixa de mensaxes e volver" }
    focus_last_message { "Go to the last message", "Ir á última mensaxe" }
    toggle_focus_view {
        "Show only messages and replies (focus view)",
        "Amosar só mensaxes e respostas (vista de concentración)"
    }
    select_agent_1 { "Select agent 1", "Seleccionar o axente 1" }
    select_agent_2 { "Select agent 2", "Seleccionar o axente 2" }
    select_agent_3 { "Select agent 3", "Seleccionar o axente 3" }
    select_agent_4 { "Select agent 4", "Seleccionar o axente 4" }
    select_agent_5 { "Select agent 5", "Seleccionar o axente 5" }
    select_agent_6 { "Select agent 6", "Seleccionar o axente 6" }
    select_agent_7 { "Select agent 7", "Seleccionar o axente 7" }
    select_agent_8 { "Select agent 8", "Seleccionar o axente 8" }
    select_agent_9 { "Select agent 9", "Seleccionar o axente 9" }
    mention_in_agent {
        "Mention the file in the agent's message",
        "Mencionar o ficheiro na mensaxe ao axente"
    }
    toggle_agents { "Show or hide the side region", "Amosar ou agochar a zona lateral" }
    toggle_review { "Show or hide the review", "Amosar ou agochar a revisión" }
    toggle_wide_review {
        "Widen the review over the conversation",
        "Alargar a revisión sobre a conversa"
    }
    /// "Changes" and, in the next one, "Files" are the tabs of those names.
    show_changes { "Show Changes", "Amosar Cambios" }
    show_files { "Show Files", "Amosar Ficheiros" }
    refresh_project { "Refresh the project", "Actualizar o proxecto" }
    next_tab { "Show the next tab", "Amosar a lapela seguinte" }
    previous_tab { "Show the previous tab", "Amosar a lapela anterior" }
    close_tab { "Close the tab", "Pechar a lapela" }
    split_editor_right { "Split the editor right", "Dividir o editor á dereita" }
    toggle_markdown_preview {
        "Preview Markdown or edit its source",
        "Previsualizar Markdown ou editar o seu código"
    }
    toggle_terminal { "Show or hide the terminal", "Amosar ou agochar o terminal" }
    larger_text { "Larger text", "Texto máis grande" }
    smaller_text { "Smaller text", "Texto máis pequeno" }
    default_text_size { "Default text size", "Tamaño do texto predeterminado" }
    open_project { "Open a project", "Abrir un proxecto" }
    /// "Settings" is the page of that name.
    open_settings { "Open Settings", "Abrir Axustes" }
    quit { "Quit Orin", "Saír de Orin" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

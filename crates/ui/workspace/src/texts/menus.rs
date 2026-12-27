/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:30.564357
+ Revised: 	2026/12/27 04:09:30.564357
*/

//! The menus: the project's, the editor's, a tab's, a file's, an agent's, a region's, + New agent's and
//! the past sessions'.

orin_i18n::texts! {
    open_projects { "Open projects", "Proxectos abertos" }
    recent { "Recent", "Recentes" }
    already_open { "This folder is open.", "Este cartafol está aberto." }
    /// Also Welcome's button.
    open_folder { "Open Folder…", "Abrir cartafol…" }
    close_folder { "Close Folder", "Pechar cartafol" }

    undo { "Undo", "Desfacer" }
    redo { "Redo", "Refacer" }
    reload { "Reload from disk", "Recargar do disco" }
    split_right { "Split right", "Dividir á dereita" }
    split_down { "Split down", "Dividir abaixo" }

    mention { "Mention in agent message", "Mencionar na mensaxe ao axente" }
    resolve_conflicts { "Resolve conflicts with agent", "Resolver os conflitos co axente" }
    /// Said when there is no agent to mention a file to.
    start_an_agent_first { "Start an agent first", "Primeiro inicia un axente" }

    rename { "Rename", "Cambiar o nome" }
    /// An agent's session.
    mark_unread { "Mark as unread", "Marcar como non lida" }

    agents { "Agents", "Axentes" }
    focus_view { "Focus view", "Vista de concentración" }
    /// The terminal's two places, apart from moving a region one place, below.
    dock_right { "Move to the right", "Acoplar á dereita" }
    dock_bottom { "Move to the bottom", "Acoplar abaixo" }
    move_left { "Move left", "Mover á esquerda" }
    move_right { "Move right", "Mover á dereita" }

    new_chat { "New chat", "Nova conversa" }
    set_up_agents { "Set up agents…", "Configurar axentes…" }

    no_past_sessions {
        "No past sessions in this project yet",
        "Aínda non hai sesións anteriores neste proxecto"
    }
    none_match { "No past sessions match", "Ningunha sesión anterior coincide" }
    search_hint { "Type to search past sessions", "Escribe para buscar sesións anteriores" }
    /// A session the agent named nothing yet.
    untitled { "Untitled session", "Sesión sen título" }
    forget { "Remove from history", "Quitar do historial" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

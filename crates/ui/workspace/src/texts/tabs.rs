/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:30.947283
+ Revised: 	2026/12/27 04:09:30.947283
*/

//! The tabs of projects, agents and documents, and why one can't close or move.

orin_i18n::texts! {
    new_agent { "New agent", "Novo axente" }
    start_an_agent { "Start an agent", "Iniciar un axente" }
    past_sessions { "Past sessions", "Sesións anteriores" }
    /// Mission control's first tab.
    all_agents(count) { "All agents ({count})", "Todos os axentes ({count})" }
    all_agents_hint { "Every agent as a live tile", "Cada axente nun mosaico en directo" }
    close_project {
        "Close project (stops its agents and terminal)",
        "Pechar o proxecto (para os seus axentes e o terminal)"
    }
    close_agent {
        "Close the tab (the agent keeps running)",
        "Pechar a lapela (o axente segue en marcha)"
    }
    /// An agent that hasn't been asked for anything.
    no_task { "No task yet", "Aínda sen tarefa" }

    /// A tab that shows a file's changes.
    changes_of(file) { "{file} (changes)", "{file} (cambios)" }
    save_before_closing { "Save or reload before closing", "Garda ou recarga antes de pechar" }
    editor_actions { "Editor actions", "Accións do editor" }
    /// "Files" is the listing of that name.
    no_document {
        "Choose a tab, or open a file from Files.",
        "Escolle unha lapela ou abre un ficheiro desde Ficheiros."
    }
    no_file { "Open a file from the Explorer.", "Abre un ficheiro desde o Explorador." }
    move_refused {
        "Save the edited file or reload it before moving it to another group.",
        "Garda o ficheiro editado ou recárgao antes de movelo a outro grupo."
    }
    /// Closing the last tab of a group would bring the other group's file over the edits.
    merge_refused {
        "Save or reload the edited file in the other group before closing this group's last tab.",
        "Garda ou recarga o ficheiro editado no outro grupo antes de pechar a última lapela deste."
    }
    outside_folder {
        "That file isn't in the open folder.",
        "Ese ficheiro non está no cartafol aberto."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

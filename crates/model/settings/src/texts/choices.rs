/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:33.015574
+ Revised: 	2026/12/27 03:56:39.584423
*/

//! The choices' names, as Settings and the regions' headers show them.

orin_i18n::texts! {
    theme_gruvbox_dark { "Gruvbox Dark Hard", "Gruvbox escuro" }
    theme_gruvbox_light { "Gruvbox Light", "Gruvbox claro" }
    theme_dark { "Orin Dark", "Orin escuro" }
    theme_light { "Orin Light", "Orin claro" }

    layout_supervisor { "Supervisor", "Supervisor" }
    layout_workbench { "Workbench", "Banco de traballo" }
    layout_mission { "Mission control", "Centro de mando" }
    /// Under the layout's card, as the two below.
    supervisor_summary {
        "Agents, conversation and review side by side",
        "Axentes, conversa e revisión en columnas"
    }
    workbench_summary {
        "Explorer, split editors, an agent column and a terminal, like VS Code",
        "Explorador, editores divididos, unha columna de axente e un terminal, como en VS Code"
    }
    mission_summary { "Every agent as a live tile", "Cada axente nun mosaico en directo" }

    section_appearance { "Appearance", "Aparencia" }
    section_accounts { "Accounts", "Contas" }
    section_agents { "Agents", "Axentes" }
    section_layout { "Layout", "Disposición" }
    section_keyboard { "Keyboard", "Teclado" }
    section_about { "About", "Acerca de" }
    section_updates { "Updates", "Actualizacións" }

    region_agents { "Agents", "Axentes" }
    region_conversation { "Conversation", "Conversa" }
    region_review { "Review", "Revisión" }
    region_documents { "Documents", "Documentos" }
    region_terminal { "Terminal", "Terminal" }
    region_sidebar { "Sidebar", "Barra lateral" }
    region_editor { "Editor", "Editor" }
    /// Mission control's grid of agent tiles.
    region_tiles { "All agents", "Todos os axentes" }

    /// What the code column shows: the file itself, or one of its changes.
    viewer_file { "File", "Ficheiro" }
    viewer_unstaged { "Unstaged", "Sen preparar" }
    viewer_staged { "Staged", "Preparado" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

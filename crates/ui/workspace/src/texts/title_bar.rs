/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:31.027729
+ Revised: 	2026/12/27 04:09:31.027729
*/

//! The title bar's buttons and boxes: Welcome, the project, the regions' toggles and the accounts.

orin_i18n::texts! {
    /// The project's button while no folder is open.
    open_a_folder { "Open a folder", "Abrir un cartafol" }
    /// The box in the middle while no folder is open.
    open_a_folder_to_start { "Open a folder to start", "Abre un cartafol para comezar" }
    /// "Welcome" is the page of that name, here and in the next one.
    close_and_welcome {
        "Close the folder and show Welcome",
        "Pechar o cartafol e amosar Benvida"
    }
    welcome { "Welcome", "Benvida" }
    ways_to_start { "Recent folders and ways to start", "Cartafoles recentes e formas de comezar" }
    /// The two last are the menu's entries.
    project_menu {
        "Recent folders, Open Folder… and Close Folder",
        "Cartafoles recentes, Abrir cartafol… e Pechar cartafol"
    }
    accounts { "Accounts", "Contas" }
    accounts_of(name) { "Accounts ({name})", "Contas ({name})" }

    /// The regions' toggles.
    hide_agents { "Hide agents", "Agochar os axentes" }
    show_agents { "Show agents", "Amosar os axentes" }
    hide_review { "Hide review", "Agochar a revisión" }
    show_review { "Show review", "Amosar a revisión" }
    hide_documents { "Hide documents", "Agochar os documentos" }
    show_documents { "Show documents", "Amosar os documentos" }
    hide_sidebar { "Hide sidebar", "Agochar a barra lateral" }
    show_sidebar { "Show sidebar", "Amosar a barra lateral" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

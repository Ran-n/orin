/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:19.676624
+ Revised: 	2026/12/27 04:09:19.676624
*/

//! The Changes tab: its list, the chosen file's diff, and why either is missing.

orin_i18n::texts! {
    no_agent {
        "Select an agent to see the files it changed.",
        "Selecciona un axente para ver os ficheiros que cambiou."
    }
    no_files { "This agent hasn't changed any files.", "Este axente non cambiou ningún ficheiro." }
    all_outside {
        "The files this agent changed are outside this project.",
        "Os ficheiros que cambiou este axente están fóra deste proxecto."
    }
    /// In place of a row's line counts, as the two after it.
    no_changes_left { "no changes left", "xa sen cambios" }
    binary { "binary", "binario" }
    not_counted_row { "not counted", "sen contar" }
    matches_head {
        "No changes left: the file matches the last commit.",
        "Xa non quedan cambios: o ficheiro coincide co último commit."
    }
    open_file { "Open file", "Abrir ficheiro" }
    open_file_help(key) {
        "Open the file to edit it ({key})",
        "Abrir o ficheiro para editalo ({key})"
    }
    /// On its own line above the file.
    not_git {
        "Not a Git repository: showing the file as it is now",
        "Non é un repositorio de Git: amósase o ficheiro tal como está agora"
    }
    diff_not_read {
        "The changes could not be read now. Choose the file again to retry.",
        "Non se puideron ler os cambios agora. Escolle de novo o ficheiro para volver tentalo."
    }
    not_counted {
        "The changed files could not be read now. Refresh the project to try again.",
        "Non se puideron ler os ficheiros cambiados agora. Actualiza o proxecto para tentalo de novo."
    }
    git_unreadable {
        "Git couldn't be read for this project, so the changed files and their diffs can't be shown. Refresh the project to try again.",
        "Non se puido ler Git neste proxecto, así que non se poden amosar os ficheiros cambiados nin as súas diferenzas. Actualiza o proxecto para tentalo de novo."
    }
    resolve { "Resolve with agent", "Resolver co axente" }
    resolve_help {
        "Ask the agent to resolve the merge conflicts",
        "Pedirlle ao axente que resolva os conflitos de fusión"
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

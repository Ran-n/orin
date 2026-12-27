/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:30.840341
+ Revised: 	2026/12/27 04:09:30.840341
*/

//! The source-control list, and the merge conflicts an agent is asked to resolve.

orin_i18n::texts! {
    not_git { "This folder isn't a Git repository.", "Este cartafol non é un repositorio de Git." }
    no_folder { "Open a folder to see its changes.", "Abre un cartafol para ver os seus cambios." }
    opening { "Opening the folder…", "Abrindo o cartafol…" }
    reading { "Reading Git status…", "Lendo o estado de Git…" }
    /// "Refresh" is the button of that name, here and in the next one.
    failed {
        "Git status couldn't be read. Refresh to try again.",
        "Non se puido ler o estado de Git. Actualiza para tentalo de novo."
    }
    refused {
        "Orin was too busy to read Git status. Refresh to try again.",
        "Orin estaba ocupado de máis para ler o estado de Git. Actualiza para tentalo de novo."
    }
    no_changes { "No changes since the last commit.", "Non hai cambios desde o último commit." }
    /// The headings of the two groups of files.
    staged { "Staged", "Preparados" }
    changes { "Changes", "Cambios" }
    resolve { "Resolve with agent", "Resolver co axente" }
    resolve_hint {
        "Ask the agent to resolve the merge conflicts",
        "Pedirlle ao axente que resolva os conflitos de fusión"
    }
    no_conflicts { "No merge conflicts are left", "Xa non quedan conflitos de fusión" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

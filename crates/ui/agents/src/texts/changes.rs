/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:04:03.845389
+ Revised: 	2026/12/27 04:04:03.845389
*/

//! The changes an agent made: accepting or undoing one in the conversation, and the files changed.

orin_i18n::texts! {
    open_file { "Open the file", "Abrir o ficheiro" }
    accept { "Accept", "Aceptar" }
    about_accept { "Keep this change", "Conservar este cambio" }
    reject { "Reject", "Rexeitar" }
    about_reject { "Undo just this change", "Desfacer só este cambio" }
    undo_question { "Undo this change?", "Desfacer este cambio?" }
    undo { "Undo", "Desfacer" }
    undoing { "Undoing…", "Desfacendo…" }
    accepted { "Accepted", "Aceptado" }
    rejected { "Rejected", "Rexeitado" }
    /// Why a change can't be rejected, as the three after it.
    later_change {
        "A later change touches the same lines: reject it first",
        "Un cambio posterior toca as mesmas liñas: rexéitao antes"
    }
    shortened {
        "This change was too long for Orin to keep whole, so it can't be undone",
        "Este cambio era longo de máis para que Orin o gardase enteiro, así que non se pode desfacer"
    }
    only_removed {
        "This change only removed text, so where it was can't be found",
        "Este cambio só quitou texto, así que non se pode atopar onde estaba"
    }
    still_working {
        "The agent is still working on this file",
        "O axente aínda está a traballar neste ficheiro"
    }
    /// The reason starts in lower case.
    not_undone(reason) { "Can't undo: {reason}", "Non se pode desfacer: {reason}" }
    /// A notice in the conversation, as the three after it.
    undid_file(path) {
        "You undid the agent's changes to {path}",
        "Desfixeches os cambios do axente en {path}"
    }
    undid_line(path, line) {
        "You undid the agent's change to {path} (line {line})",
        "Desfixeches o cambio do axente en {path} (liña {line})"
    }
    undid_lines(path, first, last) {
        "You undid the agent's change to {path} (lines {first}–{last})",
        "Desfixeches o cambio do axente en {path} (liñas {first}–{last})"
    }
    undid_creation(path) {
        "You undid the agent's change to {path}, which removed the file",
        "Desfixeches o cambio do axente en {path}, co que se eliminou o ficheiro"
    }
    changed_files(count: number) {
        "{count} changed file · click to review" | "{count} changed files · click to review",
        "{count} ficheiro cambiado · preme para revisalo" | "{count} ficheiros cambiados · preme para revisalos"
    }
    /// After the first changed files; "Changes" is the listing of that name.
    more_in_changes(hidden) { "and {hidden} more in Changes", "e {hidden} máis en Cambios" }
    review(path) { "Review {path}", "Revisar {path}" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

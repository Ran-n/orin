/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:19.758910
+ Revised: 	2026/12/27 04:09:19.758910
*/

//! Accept and Reject for a changed file: the buttons, what Reject asks, and why neither can be done.
//! `file` is its path in the project.

orin_i18n::texts! {
    accept { "Accept", "Aceptar" }
    accept_git { "Stage this file in Git", "Preparar este ficheiro en Git" }
    accept_plain { "Mark this file reviewed", "Marcar este ficheiro como revisado" }
    /// In place of the counts of a file whose change was accepted.
    accepted { "Accepted", "Aceptado" }
    reject { "Reject", "Rexeitar" }
    reject_help {
        "Undo this agent's changes to the file",
        "Desfacer os cambios deste axente no ficheiro"
    }
    ask_undo(file) {
        "Undo this agent's changes to {file}?",
        "Desfacer os cambios deste axente en {file}?"
    }
    undo { "Undo changes", "Desfacer os cambios" }
    no_edits {
        "The agent didn't report what it changed in this file",
        "O axente non indicou o que cambiou neste ficheiro"
    }
    working {
        "The agent is still working on this file",
        "O axente aínda está a traballar neste ficheiro"
    }
    busy {
        "Orin is busy. Try again in a moment.",
        "Orin está ocupado. Téntao de novo nun momento."
    }
    /// `open` is the button that opens the file, here and in the next one.
    refused(file, open) {
        "Can't undo: {file} changed after the agent's edit. Edit it by hand from {open}",
        "Non se pode desfacer: {file} cambiou despois da edición do axente. Edítao á man desde {open}"
    }
    tracked(file, open) {
        "Can't undo: Git tracks {file}, so Orin won't remove it. Edit it by hand from {open}",
        "Non se pode desfacer: Git segue {file}, así que Orin non o elimina. Edítao á man desde {open}"
    }
    unsaved(file) { "Save or reload {file} first", "Antes garda ou recarga {file}" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

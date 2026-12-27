/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:30.621424
+ Revised: 	2026/12/27 04:09:30.621424
*/

//! Why a project can't open or close now, and what fails as one does.

orin_i18n::texts! {
    closing { "Orin is closing.", "Orin estase a pechar." }
    edited {
        "Save or reload the edited file before changing projects.",
        "Garda ou recarga o ficheiro editado antes de cambiar de proxecto."
    }
    opening {
        "Wait for the current folder to finish opening.",
        "Agarda a que remate de abrirse o cartafol actual."
    }
    agent_starting {
        "Wait for the agent that is starting, then close the project.",
        "Agarda polo axente que se está a iniciar e despois pecha o proxecto."
    }
    /// `count` is the most Orin opens, always several.
    full(count) {
        "{count} projects are open, the most at once. Close one first.",
        "Hai {count} proxectos abertos, o máximo á vez. Pecha un primeiro."
    }
    /// A file was edited while the other folder was opening.
    switch_refused {
        "Save or reload the edited file, then open the other folder again.",
        "Garda ou recarga o ficheiro editado e despois abre de novo o outro cartafol."
    }
    /// The title of the system's folder picker.
    pick { "Open project", "Abrir proxecto" }
    picker_failed {
        "The folder picker could not open. Try again or start Orin with --project PATH.",
        "Non se puido abrir o selector de cartafoles. Téntao de novo ou inicia Orin con --project RUTA."
    }
    cleanup_failed {
        "The previous sessions could not stop cleanly. Close Orin before starting more work.",
        "Non se puideron parar ben as sesións anteriores. Pecha Orin antes de comezar máis traballo."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

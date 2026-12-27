/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:31.091760
+ Revised: 	2026/12/27 04:09:31.091760
*/

//! The Welcome page: ways to start, the recent folders and the first steps.

orin_i18n::texts! {
    tagline { "Supervise your coding agents", "Supervisa os teus axentes de programación" }
    start { "Start", "Comezar" }
    recent { "Recent", "Recentes" }
    get_started { "Get started", "Primeiros pasos" }
    choose_a_folder { "Choose a project folder", "Escoller un cartafol de proxecto" }
    no_recent { "Folders you open appear here.", "Aquí aparecen os cartafoles que abras." }
    forget { "Remove from Recent", "Quitar de Recentes" }
    /// A recent folder, and why it can't be opened now.
    blocked(folder, reason) { "{folder}: {reason}", "{folder}: {reason}" }

    theme { "Make it yours", "Ponllo ao teu gusto" }
    theme_about {
        "Pick a theme, the interface and code fonts, and the text size.",
        "Escolle un tema, os tipos de letra da interface e do código, e o tamaño do texto."
    }
    agents { "Connect your agents", "Conecta os teus axentes" }
    agents_about {
        "Sign in to Claude Code and Codex with their own tools; Orin starts them for you.",
        "Inicia sesión en Claude Code e Codex coas súas propias ferramentas; Orin iníciaos por ti."
    }
    layout { "Arrange the window", "Organiza a xanela" }
    layout_about {
        "Drag headers to move the agents, conversation, and review; drag dividers to resize.",
        "Arrastra as cabeceiras para mover os axentes, a conversa e a revisión; arrastra os separadores para cambiar o tamaño."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

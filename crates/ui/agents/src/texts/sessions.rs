/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:04:04.088992
+ Revised: 	2026/12/27 04:17:51.242400
*/

//! The list of agents: its headings, what each session and project does, naming and closing them.

orin_i18n::texts! {
    /// What an agent is doing, beside its dot.
    connecting { "Connecting…", "Conectando…" }
    ready { "Ready", "Listo" }
    working { "Working…", "Traballando…" }
    needs_approval { "Needs your approval", "Precisa a túa aprobación" }
    cancelling { "Cancelling…", "Cancelando…" }
    sign_in_required { "Sign in required", "Cómpre iniciar sesión" }
    stopped_after_error { "Stopped after an error", "Parou por un erro" }
    stopped { "Stopped", "Parado" }
    /// What a project's agents do, beside its name.
    need_you(count: number) {
        "Needs you" | "{count} need you",
        "Precisa de ti" | "{count} precisan de ti"
    }
    /// How many of a project's agents work.
    count_working(count) { "{count} working", "{count} traballando" }
    no_agents { "No agents", "Sen axentes" }
    not_started { "Not started", "Sen iniciar" }
    /// "New agent" is the button of that name.
    no_sessions {
        "No sessions yet. Start Orin with + New agent.",
        "Aínda non hai sesións. Inicia Orin con + Novo axente."
    }
    /// The headings of the open projects and of the chats.
    projects { "Projects", "Proxectos" }
    chats { "Chats", "Conversas" }
    /// A chat's name before it has a task.
    chat(number) { "Chat {number}", "Conversa {number}" }
    /// In the empty field that names a session.
    session_name { "Session name", "Nome da sesión" }
    close_session(status) { "Close session ({status})", "Pechar esta sesión ({status})" }
    unsent_message {
        "Send or clear the unsent message to close this session",
        "Envía ou borra a mensaxe pendente para pechar esta sesión"
    }
    unsent_draft {
        "This session has an unsent message. Send it or clear the box before closing the session.",
        "Esta sesión ten unha mensaxe sen enviar. Envíaa ou baleira a caixa antes de pechar a sesión."
    }
    close_project {
        "Close project (stops its agents and terminal)",
        "Pechar proxecto (detén os seus axentes e o terminal)"
    }
    stop_failed {
        "The agent could not stop cleanly. Close Orin before starting more work.",
        "O axente non puido parar correctamente. Pecha Orin antes de comezar máis traballo."
    }
    chat_folder_left {
        "The chat's folder could not be deleted. Orin deletes it at its next start.",
        "Non se puido eliminar o cartafol da conversa. Orin elimínao no próximo inicio."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

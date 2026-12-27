/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:43:34.673203
+ Revised: 	2026/12/27 03:43:34.673203
*/

//! A session at a glance: its group in the list, and the line on what it does or needs.

orin_i18n::texts! {
    /// The heading over the agents waiting on the person.
    group_needs_you { "Needs you", "Precisan de ti" }
    /// The heading over the agents at work.
    group_working { "Working", "Traballando" }
    /// The heading over the agents with nothing under way.
    group_ready { "Ready", "Listos" }
    /// What the agent wants permission for.
    asks(title) { "Asks: {title}", "Pide: {title}" }
    asks_permission { "Asks for permission", "Pide permiso" }
    sign_in_needed { "Sign-in needed", "Cómpre iniciar sesión" }
    stopped { "Stopped", "Parado" }
    stopped_because(reason) { "Stopped: {reason}", "Parado: {reason}" }
    reopening { "Reopening…", "Reabrindo…" }
    starting { "Starting…", "Iniciando…" }
    thinking { "Thinking…", "Pensando…" }
    to_review(count: number) {
        "{count} file to review" | "{count} files to review",
        "{count} ficheiro por revisar" | "{count} ficheiros por revisar"
    }
    /// What the agent is doing, and how many files it changed so far.
    step_and_files(count: number, step) {
        "{step} · {count} file" | "{step} · {count} files",
        "{step} · {count} ficheiro" | "{step} · {count} ficheiros"
    }
    waiting { "Waiting for your intention", "Agardando as túas instrucións" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

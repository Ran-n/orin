/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:30.895386
+ Revised: 	2026/12/27 04:09:30.895386
*/

//! The status bar: what Orin is doing, the branch, the open file's language and the agents.

orin_i18n::texts! {
    closing {
        "Stopping sessions and saving workspace…",
        "Parando as sesións e gardando o espazo de traballo…"
    }
    opening_project { "Opening project…", "Abrindo o proxecto…" }
    not_saving {
        "Workspace settings are not being saved",
        "Os axustes do espazo de traballo non se están a gardar"
    }
    ready { "Ready", "Listo" }
    retry_saving { "Retry saving", "Tentar gardar de novo" }
    git_failed { "Git status unavailable", "Estado de Git non dispoñible" }
    /// In the branch's place, when a commit is checked out instead of a branch.
    detached { "detached", "sen rama" }
    branch(count: number) {
        "Git branch · {count} changed file" | "Git branch · {count} changed files",
        "Rama de Git · {count} ficheiro cambiado" | "Rama de Git · {count} ficheiros cambiados"
    }
    agents(count: number) {
        "{count} agent" | "{count} agents",
        "{count} axente" | "{count} axentes"
    }
    /// The language of a file Orin has no colours for.
    plain_text { "Plain Text", "Texto simple" }
    terminal { "Terminal", "Terminal" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

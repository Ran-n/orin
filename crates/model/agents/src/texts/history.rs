/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:43:34.577103
+ Revised: 	2026/12/27 03:43:34.577103
*/

//! The record of past sessions, and opening one of them again.

orin_i18n::texts! {
    unread {
        "The session history could not be read",
        "Non se puido ler o historial de sesións"
    }
    no_folder { "The session history has no folder", "O historial de sesións non ten cartafol" }
    folder_not_made {
        "The session history's folder could not be made",
        "Non se puido crear o cartafol do historial de sesións"
    }
    unwritten {
        "The session history could not be written",
        "Non se puido escribir o historial de sesións"
    }
    unsaved {
        "The session history could not be saved",
        "Non se puido gardar o historial de sesións"
    }
    not_set_aside {
        "The damaged session history could not be set aside",
        "Non se puido apartar o historial de sesións danado"
    }
    reopen_not_offered {
        "Couldn't reopen this session: the agent no longer offers to open earlier sessions.",
        "Non se puido reabrir esta sesión: o axente xa non ofrece abrir sesións anteriores."
    }
    reopen_gone {
        "Couldn't reopen this session: the agent no longer has it.",
        "Non se puido reabrir esta sesión: o axente xa non a ten."
    }
    reopen_refused {
        "Couldn't reopen this session: the agent refused to open it.",
        "Non se puido reabrir esta sesión: o axente negouse a abrila."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

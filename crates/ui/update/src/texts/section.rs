/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:23.985497
+ Revised: 	2026/12/27 04:17:07.165372
*/

//! Settings › Updates.

orin_i18n::texts! {
    automatic { "Check for updates automatically", "Buscar actualizacións automaticamente" }
    /// `button` is [`check_now`].
    automatic_help(button) {
        "At every start, and each hour while it is open, Orin asks GitHub and GitLab for its newest release. Nothing about you or your projects is sent. Off means Orin only checks when you press {button}.",
        "Ao iniciarse, e cada hora mentres está aberto, Orin pregunta en GitHub e GitLab pola súa última versión publicada. Non se envía nada sobre ti nin sobre os teus proxectos. Se o desactivas, Orin só comproba cando premes {button}."
    }
    status { "Status", "Estado" }
    status_help { "The result of the last check.", "O resultado da última comprobación." }
    check_now { "Check now", "Comprobar agora" }
    check_now_help { "Ask for the newest release now", "Preguntar agora pola última versión publicada" }
    stop_skipping(version) { "Stop skipping {version}", "Deixar de saltar {version}" }
    stop_skipping_help {
        "Offer this version again and check now",
        "Ofrecer de novo esta versión e comprobar agora"
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

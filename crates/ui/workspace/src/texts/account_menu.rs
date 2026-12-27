/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:30.423576
+ Revised: 	2026/12/27 04:09:30.423576
*/

//! The account menu: who is signed in to Orin, and each agent's sign-in at a glance.

orin_i18n::texts! {
    not_signed_in { "Not signed in", "Sen sesión iniciada" }
    /// Under it: what signing in gives.
    why_sign_in {
        "Sign in to keep your preferences on every computer",
        "Inicia sesión para ter as túas preferencias en todos os ordenadores"
    }
    sign_in { "Sign in to Orin…", "Iniciar sesión en Orin…" }
    manage { "Manage account…", "Xestionar a conta…" }
    sign_out { "Sign out", "Pechar sesión" }
    manage_agents { "Manage agent accounts…", "Xestionar as contas dos axentes…" }
    /// Beside each agent, as those below.
    checking { "Checking…", "Comprobando…" }
    not_checked { "Not checked", "Sen comprobar" }
    signed_in { "Signed in", "Con sesión iniciada" }
    not_installed { "Not installed", "Sen instalar" }
    unknown { "Status unknown", "Estado descoñecido" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

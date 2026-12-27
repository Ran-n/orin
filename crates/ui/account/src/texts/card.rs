/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:18.172090
+ Revised: 	2026/12/27 04:09:18.172090
*/

//! The card's heading, what it says while a request runs, and a service that can't be reached.

orin_i18n::texts! {
    heading { "Orin account", "Conta de Orin" }
    about {
        "Optional. It carries your profile and preferences to every computer you sign in on.",
        "Opcional. Leva o teu perfil e as túas preferencias a cada ordenador onde inicies sesión."
    }
    creating { "Creating the account…", "Creando a conta…" }
    signing_in { "Signing in…", "Iniciando sesión…" }
    recovering { "Recovering the account…", "Recuperando a conta…" }
    signing_out { "Signing out…", "Pechando a sesión…" }
    signing_out_others {
        "Signing out the other devices…",
        "Pechando a sesión nos outros dispositivos…"
    }
    listing_devices {
        "Listing the signed-in devices…",
        "Obtendo os dispositivos con sesión iniciada…"
    }
    changing_password { "Changing the password…", "Cambiando o contrasinal…" }
    deleting { "Deleting the account…", "Eliminando a conta…" }
    checking { "Checking the sign-in…", "Comprobando a sesión…" }
    stop_waiting {
        "Stop waiting for the account service (Esc)",
        "Deixar de agardar polo servizo de contas (Esc)"
    }
    unreachable(username) {
        "Orin's account service can't be reached, so @{username} isn't checked. Orin works without it.",
        "Non se pode conectar co servizo de contas de Orin, así que non se comprobou @{username}. Orin funciona sen el."
    }
    /// The credential store keeps nothing on this system.
    this_run_only {
        "The system's credential store isn't available, so this sign-in lasts until Orin quits.",
        "O almacén de credenciais do sistema non está dispoñible, así que esta sesión dura ata que se peche Orin."
    }
    no_thread {
        "Orin couldn't start its account requests. Try again.",
        "Orin non puido iniciar as peticións da conta. Téntao de novo."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

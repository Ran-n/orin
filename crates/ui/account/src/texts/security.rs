/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:19.108819
+ Revised: 	2026/12/27 04:09:19.108819
*/

//! The rows for the signed-in devices, the password and the deletions.

orin_i18n::texts! {
    devices { "Signed-in devices", "Dispositivos con sesión iniciada" }
    devices_not_listed {
        "The devices are listed once Orin asks the service.",
        "Os dispositivos aparecerán cando Orin pregunte ao servizo."
    }
    sign_out_others { "Sign out other devices", "Pechar as outras sesións" }
    sign_out_others_help {
        "Sign this account out on every other device",
        "Pechar a sesión desta conta en todos os outros dispositivos"
    }
    no_other_device {
        "No other device is signed in",
        "Ningún outro dispositivo ten a sesión iniciada"
    }
    /// After this computer's name in the list.
    this_computer { "(this computer)", "(este ordenador)" }
    password { "Password", "Contrasinal" }
    change_password { "Change password", "Cambiar o contrasinal" }
    current_password { "Current password", "Contrasinal actual" }
    new_password { "New password", "Contrasinal novo" }
    delete_synced { "Delete synced preferences", "Eliminar as preferencias sincronizadas" }
    /// Opens the panel that asks for the password.
    delete_account_ask { "Delete account…", "Eliminar a conta…" }
    delete_account { "Delete account", "Eliminar a conta" }
    delete_account_help {
        "Deleting the account deletes it on the account service, with its sign-ins on every device. Orin's settings on this computer stay as they are. It can't be undone.",
        "Ao eliminar a conta, elimínase no servizo de contas, coas súas sesións en todos os dispositivos. Os axustes de Orin neste ordenador quedan como están. Non se pode desfacer."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

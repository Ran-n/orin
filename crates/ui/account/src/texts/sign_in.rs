/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:19.315331
+ Revised: 	2026/12/27 04:09:19.315331
*/

//! Signed out: the offer, the form that signs in, creates or recovers an account, and the recovery
//! code shown after the last two.

orin_i18n::texts! {
    not_signed_in {
        "Not signed in. Orin works without an account.",
        "Sen sesión iniciada. Orin funciona sen conta."
    }
    sign_in { "Sign in", "Iniciar sesión" }
    create { "Create account", "Crear unha conta" }
    /// Closes the form.
    not_now { "Not now", "Agora non" }
    recover { "Recover and sign in", "Recuperar e iniciar sesión" }
    forgot { "Forgot password?", "Esqueciches o contrasinal?" }
    back { "Back to sign in", "Volver ao inicio de sesión" }
    username { "Username", "Nome de usuario" }
    recovery_code { "Recovery code", "Código de recuperación" }
    show_password { "Show the password", "Amosar o contrasinal" }
    hide_password { "Hide the password", "Agochar o contrasinal" }
    keep_code {
        "Keep this recovery code somewhere safe, such as a password manager. It is the only way back in if you forget the password: losing both loses the account. Orin shows it once.",
        "Garda este código de recuperación nun lugar seguro, como un xestor de contrasinais. É o único xeito de volver entrar se esqueces o contrasinal: se perdes os dous, perdes a conta. Orin amósao unha soa vez."
    }
    copy_code { "Copy the recovery code", "Copiar o código de recuperación" }
    saved_code { "I saved it", "Xa o gardei" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:32.645396
+ Revised: 	2026/12/27 03:49:32.645396
*/

//! Why a request to the account service failed, or why this computer is signed out.

orin_i18n::texts! {
    signed_out_elsewhere {
        "This computer was signed out, perhaps from another device. Your settings here stay as they are.",
        "Pechouse a sesión neste ordenador, quizais desde outro dispositivo. Os teus axustes seguen aquí como estaban."
    }
    /// The settings named an account, but the credential store has no sign-in for it.
    not_kept {
        "This computer's sign-in wasn't kept, so Orin is signed out. Your settings here stay as they are.",
        "Non se gardou o inicio de sesión deste ordenador, así que Orin está sen sesión. Os teus axustes seguen aquí como estaban."
    }
    wrong_credentials {
        "The username or password is wrong.",
        "O nome de usuario ou o contrasinal non son correctos."
    }
    wrong_recovery {
        "The username or recovery code is wrong.",
        "O nome de usuario ou o código de recuperación non son correctos."
    }
    wrong_password { "The password is wrong.", "O contrasinal non é correcto." }
    registration_closed {
        "The account service isn't taking new accounts at the moment.",
        "O servizo de contas non admite contas novas neste momento."
    }
    username_taken {
        "That username is taken. Try another one.",
        "Ese nome de usuario xa está collido. Proba con outro."
    }
    bad_username {
        "The service didn't take that username.",
        "O servizo non aceptou ese nome de usuario."
    }
    weak_password {
        "The service didn't take that password: use 10 to 128 characters, not the username.",
        "O servizo non aceptou ese contrasinal: usa de 10 a 128 caracteres, e non o nome de usuario."
    }
    bad_device_name {
        "The service didn't take this computer's name.",
        "O servizo non aceptou o nome deste ordenador."
    }
    busy {
        "The account service is busy. Try again in a moment.",
        "O servizo de contas está ocupado. Téntao de novo nun momento."
    }
    unavailable {
        "The account service has a problem of its own. Try again later.",
        "O servizo de contas ten un problema propio. Téntao de novo máis tarde."
    }
    /// A request the service didn't expect: a fault of Orin's own.
    not_understood {
        "The account service didn't understand Orin's request. Try again, or update Orin.",
        "O servizo de contas non entendeu a petición de Orin. Téntao de novo ou actualiza Orin."
    }
    unreachable {
        "Orin's account service can't be reached. Orin works without it.",
        "Non se pode conectar co servizo de contas de Orin. Orin funciona sen el."
    }
    unreadable {
        "The account service's answer couldn't be read. Try again, or update Orin.",
        "Non se puido ler a resposta do servizo de contas. Téntao de novo ou actualiza Orin."
    }
    /// A rate limit that doesn't say how long it lasts.
    too_many {
        "Too many attempts. Wait a little, then try again.",
        "Demasiados intentos. Agarda un pouco e téntao de novo."
    }
    too_many_seconds(seconds: number) {
        "Too many attempts. Try again in {seconds} second."
            | "Too many attempts. Try again in {seconds} seconds.",
        "Demasiados intentos. Téntao de novo dentro de {seconds} segundo."
            | "Demasiados intentos. Téntao de novo dentro de {seconds} segundos."
    }
    too_many_minutes(minutes: number) {
        "Too many attempts. Try again in {minutes} minute."
            | "Too many attempts. Try again in {minutes} minutes.",
        "Demasiados intentos. Téntao de novo dentro de {minutes} minuto."
            | "Demasiados intentos. Téntao de novo dentro de {minutes} minutos."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

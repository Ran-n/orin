/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:32.683129
+ Revised: 	2026/12/27 03:49:32.683129
*/

//! What a field still lacks, said under it as the user types.

orin_i18n::texts! {
    username_short { "At least 3 characters", "Polo menos 3 caracteres" }
    username_long { "At most 32 characters", "Como máximo 32 caracteres" }
    username_start { "Start with a letter", "Comeza cunha letra" }
    username_characters { "Only letters, digits, _ and -", "Só letras, cifras, _ e -" }
    password_short { "At least 10 characters", "Polo menos 10 caracteres" }
    password_long { "At most 128 characters", "Como máximo 128 caracteres" }
    password_is_username { "Not the same as the username", "Distinto do nome de usuario" }
    password_missing { "Enter the password", "Escribe o contrasinal" }
    recovery_code {
        "The 32 letters and digits Orin showed you",
        "As 32 letras e cifras que che amosou Orin"
    }
    display_name_control { "No control characters", "Sen caracteres de control" }
    display_name_long { "At most 40 characters", "Como máximo 40 caracteres" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

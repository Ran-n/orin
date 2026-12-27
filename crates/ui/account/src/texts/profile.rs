/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:18.641603
+ Revised: 	2026/12/27 04:09:18.641603
*/

//! The profile row: the picture, the display name and Sign out.

orin_i18n::texts! {
    display_name { "Display name", "Nome visible" }
    /// In the empty display name field.
    your_name { "Your name", "O teu nome" }
    choose_picture { "Choose picture…", "Escoller imaxe…" }
    choose_picture_help {
        "Choose a PNG, JPEG or WebP picture, or drop one on the avatar",
        "Escolle unha imaxe PNG, JPEG ou WebP, ou solta unha no avatar"
    }
    /// The title of the system's file picker.
    picker_title { "Choose picture", "Escoller imaxe" }
    picker_failed {
        "The file picker could not open. Try again, or drop a picture on the avatar.",
        "Non se puido abrir o selector de ficheiros. Téntao de novo ou solta unha imaxe no avatar."
    }
    remove_picture { "Remove picture", "Quitar a imaxe" }
    /// Sends again what failed, here and in the sync row.
    retry { "Retry", "Tentar de novo" }
    sign_out { "Sign out", "Pechar sesión" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

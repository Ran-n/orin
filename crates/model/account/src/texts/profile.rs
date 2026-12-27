/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:32.723891
+ Revised: 	2026/12/27 03:49:32.723891
*/

//! Why the picture or the display name wasn't changed.

orin_i18n::texts! {
    /// `reason` is a whole sentence of its own, as in the three below.
    picture_not_saved(reason) {
        "The picture wasn't saved. {reason}",
        "Non se gardou a imaxe. {reason}"
    }
    picture_not_removed(reason) {
        "The picture wasn't removed. {reason}",
        "Non se quitou a imaxe. {reason}"
    }
    name_not_saved(reason) {
        "The display name wasn't saved. {reason}",
        "Non se gardou o nome visible. {reason}"
    }
    picture_not_fetched(reason) {
        "The picture couldn't be fetched. {reason}",
        "Non se puido obter a imaxe. {reason}"
    }
    picture_not_cached {
        "The picture couldn't be kept on this computer, so Orin fetches it again at the next start.",
        "Non se puido gardar a imaxe neste ordenador, así que Orin volverá obtela no próximo inicio."
    }
    file_too_large {
        "That file is over 20 MiB. Choose a smaller picture.",
        "Ese ficheiro pasa de 20 MiB. Escolle unha imaxe máis pequena."
    }
    too_many_pixels {
        "That picture is over 8,192 pixels a side. Choose a smaller one.",
        "Esa imaxe pasa de 8192 píxeles por lado. Escolle unha máis pequena."
    }
    not_a_picture {
        "Choose a PNG, JPEG or WebP picture.",
        "Escolle unha imaxe PNG, JPEG ou WebP."
    }
    damaged {
        "That picture is damaged or cut off. Choose another one.",
        "Esa imaxe está danada ou incompleta. Escolle outra."
    }
    unreadable_file {
        "Orin couldn't read that file. Choose another one.",
        "Orin non puido ler ese ficheiro. Escolle outro."
    }
    not_encoded {
        "Orin couldn't prepare that picture. Try another one.",
        "Orin non puido preparar esa imaxe. Proba con outra."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

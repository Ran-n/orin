/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:32.946152
+ Revised: 	2026/12/27 03:49:32.946152
*/

//! Why an agent's edits to a file weren't undone.

orin_i18n::texts! {
    no_edits { "The agent made no edit to this file", "O axente non editou este ficheiro" }
    not_found {
        "An edit's text isn't in the file any more",
        "O texto dunha edición xa non está no ficheiro"
    }
    found_twice {
        "An edit's text is in the file more than once",
        "O texto dunha edición está máis dunha vez no ficheiro"
    }
    shortened {
        "An edit was too long for Orin to keep whole",
        "Unha edición era longa de máis para que Orin a gardase enteira"
    }
    tracked {
        "Git tracks this file, so Orin won't remove it as one the agent created",
        "Git segue este ficheiro, así que Orin non o elimina coma se o crease o axente"
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

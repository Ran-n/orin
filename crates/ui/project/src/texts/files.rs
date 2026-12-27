/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:19.847725
+ Revised: 	2026/12/27 04:09:19.847725
*/

//! What stands in the Files tree where a folder's entries would be.

orin_i18n::texts! {
    too_deep {
        "Folders this deep aren't shown here. Open a parent folder as the project to see them.",
        "Aquí non se amosan os cartafoles tan profundos. Abre como proxecto un cartafol superior para velos."
    }
    more_entries {
        "Showing the first 1,000 entries in this folder.",
        "Amósanse os primeiros 1000 elementos deste cartafol."
    }
    empty_folder { "This folder is empty.", "Este cartafol está baleiro." }
    loading { "Loading…", "Cargando…" }
    /// Its read couldn't start, which the error banner says.
    not_read { "Not read yet.", "Aínda sen ler." }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:16:19.722761
+ Revised: 	2026/12/27 03:16:19.722761
*/

//! Words several parts of Orin show, so each is said one way everywhere.

crate::texts! {
    cancel { "Cancel", "Cancelar" }
    close { "Close", "Pechar" }
    save { "Save", "Gardar" }
    reload { "Reload", "Recargar" }
    retry { "Try again", "Tentar de novo" }
    delete { "Delete", "Eliminar" }
    remove { "Remove", "Quitar" }
    copy { "Copy", "Copiar" }
    copied { "Copied", "Copiado" }
    settings { "Settings", "Axustes" }
    language { "Language", "Lingua" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        crate::check::texts(super::ALL);
    }
}

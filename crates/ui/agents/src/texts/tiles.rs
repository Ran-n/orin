/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:04:04.132135
+ Revised: 	2026/12/27 04:04:04.132135
*/

//! Mission control's tiles.

orin_i18n::texts! {
    /// The title of a session nothing was asked of.
    no_task { "No task yet", "Aínda sen tarefa" }
    files(count: number) { "{count} file" | "{count} files", "{count} ficheiro" | "{count} ficheiros" }
    /// The lines of a request that don't fit.
    more(count) { "+{count} more", "+{count} máis" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

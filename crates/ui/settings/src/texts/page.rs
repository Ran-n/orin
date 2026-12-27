/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:22.576518
+ Revised: 	2026/12/27 04:09:22.576518
*/

//! The page around its sections.

orin_i18n::texts! {
    close { "Close settings (Esc)", "Pechar os axustes (Esc)" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

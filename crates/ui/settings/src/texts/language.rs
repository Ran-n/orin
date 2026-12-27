/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:23:04.999866
+ Revised: 	2026/12/27 04:09:21.062720
*/

//! Settings › Appearance › Language.

orin_i18n::texts! {
    /// Under the heading: where the choice is kept, and what is used without one.
    kept {
        "Kept on this computer. Until you choose one, Orin uses the system's.",
        "Gárdase neste ordenador. Mentres non escollas unha, Orin usa a do sistema."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

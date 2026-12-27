/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:33.050600
+ Revised: 	2026/12/27 03:56:39.547300
*/

//! Why a variable typed in Settings › Agents › Launch isn't used, said under it.

orin_i18n::texts! {
    not_a_name { "Not a variable name", "Non é un nome de variable" }
    path_refused {
        "Orin sets PATH; add tool folders in Settings › Accounts instead",
        "Orin xa define PATH; engade os cartafoles das ferramentas en Axustes › Contas"
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

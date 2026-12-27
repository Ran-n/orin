/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:20.443327
+ Revised: 	2026/12/27 04:09:20.443327
*/

//! Settings › Appearance: the themes, the fonts and the text size.

orin_i18n::texts! {
    theme { "Theme", "Tema" }
    /// `default` is the theme's name.
    theme_help(default) {
        "Colours for the whole window. {default} is the default.",
        "Cores para toda a xanela. O predeterminado é {default}."
    }
    interface_font { "Interface font", "Tipo de letra da interface" }
    interface_font_help {
        "Used for menus, buttons, conversations, and the Markdown preview.",
        "Para os menús, os botóns, as conversas e a vista previa de Markdown."
    }
    choose_interface_font { "Choose the interface font", "Escoller o tipo de letra da interface" }
    code_font { "Code font", "Tipo de letra do código" }
    code_font_help {
        "Used for the editor, the terminal, diffs, and code blocks.",
        "Para o editor, o terminal, as diferenzas e os bloques de código."
    }
    choose_code_font { "Choose the code font", "Escoller o tipo de letra do código" }
    system_default(font) { "System default ({font})", "Predeterminado do sistema ({font})" }
    /// A chosen font the list doesn't offer.
    font_not_available(font) { "{font} (not available)", "{font} (non dispoñible)" }
    loading_fonts { "Loading fonts…", "Cargando os tipos de letra…" }
    /// Drawn in the chosen font: a sentence with every letter, and characters easily confused.
    font_sample {
        "The quick brown fox jumps over the lazy dog · 0O 1lI {}[]",
        "Fíxate, o mesquiño bacharel pide vinganza · 0O 1lI {}[]"
    }
    text_size { "Text size", "Tamaño do texto" }
    /// Each value is a key, or [`no_key`].
    text_size_help(smaller, larger, reset) {
        "Everything grows with it. {smaller} and {larger} change it anywhere; {reset} resets it.",
        "Todo medra con el. En calquera sitio: {smaller} para reducilo, {larger} para aumentalo e {reset} para restablecelo."
    }
    /// In place of a key in [`text_size_help`].
    no_key { "No key", "sen tecla" }
    smaller { "Smaller", "Reducir" }
    smaller_help { "Smaller text", "Texto máis pequeno" }
    larger { "Larger", "Aumentar" }
    larger_help { "Larger text", "Texto máis grande" }
    default_size(size) { "Default ({size} px)", "Predeterminado ({size} px)" }
    default_size_help { "Default text size", "Tamaño do texto predeterminado" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

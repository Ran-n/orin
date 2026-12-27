/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:20.559462
+ Revised: 	2026/12/27 04:09:20.559462
*/

//! Settings › Keyboard.

orin_i18n::texts! {
    /// In the empty search field.
    search { "Search shortcuts", "Buscar atallos" }
    no_match {
        "No shortcut matches. Search for what it does or for its keys.",
        "Ningún atallo coincide. Busca polo que fai ou polas súas teclas."
    }
    change_keys {
        "Click, then press the new keys",
        "Preme aquí e despois preme as teclas novas"
    }
    /// In place of a row's keys while it records.
    recording {
        "Press the new keys… (Esc to cancel, Backspace for no key)",
        "Preme as teclas novas… (Esc para cancelar, Backspace para deixalo sen tecla)"
    }
    /// The same after a key that wasn't taken; `why` is one of the two below.
    recording_again(why) {
        "{why}. Press the new keys… (Esc to cancel, Backspace for no key)",
        "{why}. Preme as teclas novas… (Esc para cancelar, Backspace para deixalo sen tecla)"
    }
    key_types { "Add Ctrl, Alt or Cmd", "Engade Ctrl, Alt ou Cmd" }
    key_edits { "That key edits text", "Esa tecla edita texto" }
    no_key { "No key", "Sen tecla" }
    /// Two keys that run the same action.
    either_key(keys, key) { "{keys}  or  {key}", "{keys}  ou  {key}" }
    /// `actions` are the other shortcuts' names, with commas.
    also(key, actions) { "{key} is also {actions}", "{key} tamén é de: {actions}" }
    use_here { "Use here", "Usar aquí" }
    /// One shortcut's button, and the heading over the one that resets them all.
    reset { "Reset", "Restablecer" }
    reset_all_help {
        "Every shortcut back to the keys Orin starts with.",
        "Todos os atallos volven ás teclas coas que vén Orin."
    }
    reset_all { "Reset all shortcuts", "Restablecer todos os atallos" }
    reset_all_question { "Reset all?", "Restablecer todos?" }
    yes { "Yes", "Si" }
    no { "No", "Non" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

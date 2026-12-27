/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:33.086659
+ Revised: 	2026/12/27 03:49:33.086659
*/

//! What the notice about a settings file Orin can't use calls the value at fault.
//!
//! [`SettingsError::Invalid`](crate::SettingsError::Invalid) names the value in English, for the log;
//! that name finds the words here.

orin_i18n::texts! {
    account { "account", "conta" }
    agent_launch { "agent launch", "inicio dos axentes" }
    agent_options { "agent options", "opcións dos axentes" }
    agent_tool_folders { "agent tool folders", "cartafoles de ferramentas dos axentes" }
    chat_window { "chat window", "xanela da conversa" }
    column_state { "column state", "estado das columnas" }
    editor_cursor { "editor cursor", "cursor do editor" }
    expanded_folders { "expanded folders", "cartafoles despregados" }
    find_query { "find query", "texto da busca" }
    font_name { "font name", "nome do tipo de letra" }
    keyboard_search { "keyboard search", "busca de atallos" }
    keyboard_shortcuts { "keyboard shortcuts", "atallos de teclado" }
    layout { "layout", "disposición" }
    open_projects { "open projects", "proxectos abertos" }
    project_relative_path { "project-relative path", "ruta relativa ao proxecto" }
    recent_projects { "recent projects", "proxectos recentes" }
    remembered_path { "remembered path", "ruta lembrada" }
    schema_version { "schema version", "versión do esquema" }
    selected_file_path { "selected file path", "ruta do ficheiro escollido" }
    selected_provider { "selected_provider", "axente escollido" }
    /// The file's `settings`, of the first schemas.
    not_an_object { "settings must be an object", "os axustes teñen que ser un obxecto" }
    file_too_large { "settings file exceeds 1 MiB", "o ficheiro de axustes pasa de 1 MiB" }
    skipped_version { "skipped update version", "versión saltada" }
    terminal_visibility { "terminal visibility", "visibilidade do terminal" }
    text_size { "text size", "tamaño do texto" }
    viewer_mode { "viewer mode", "modo do visor" }
    window_position { "window position", "posición da xanela" }
    window_position_scale { "window position scale", "escala da posición da xanela" }
    window_size { "window size", "tamaño da xanela" }
}

/// A value's name in its error, and what says it in the language in use.
type Value = (&'static str, fn() -> &'static str);

/// Every value the settings refuse.
const VALUES: [Value; 29] = [
    ("account", account),
    ("agent launch", agent_launch),
    ("agent options", agent_options),
    ("agent tool folders", agent_tool_folders),
    ("chat window", chat_window),
    ("column state", column_state),
    ("editor cursor", editor_cursor),
    ("expanded folders", expanded_folders),
    ("find query", find_query),
    ("font name", font_name),
    ("keyboard search", keyboard_search),
    ("keyboard shortcuts", keyboard_shortcuts),
    ("layout", layout),
    ("open projects", open_projects),
    ("project-relative path", project_relative_path),
    ("recent projects", recent_projects),
    ("remembered path", remembered_path),
    ("schema version", schema_version),
    ("selected file path", selected_file_path),
    ("selected_provider", selected_provider),
    ("settings must be an object", not_an_object),
    ("settings file exceeds 1 MiB", file_too_large),
    ("skipped update version", skipped_version),
    ("terminal visibility", terminal_visibility),
    ("text size", text_size),
    ("viewer mode", viewer_mode),
    ("window position", window_position),
    ("window position scale", window_position_scale),
    ("window size", window_size),
];

/// The value an [`Invalid`](crate::SettingsError::Invalid) error calls `name`, in the language in use.
pub fn value_text(name: &'static str) -> &'static str {
    let known = VALUES.iter().find(|(value, _)| *value == name);
    known.map_or(name, |(_, text)| text())
}

#[cfg(test)]
mod tests {
    use super::{VALUES, value_text};
    use orin_i18n::{Language, within};

    /// The code that refuses a value.
    const REFUSING: [&str; 4] = [
        include_str!("../model/validate.rs"),
        include_str!("../model/migrate.rs"),
        include_str!("../model/workspace.rs"),
        include_str!("../store.rs"),
    ];

    /// The last quoted text of every `opening` … `closing` in `code`.
    fn named<'a>(code: &'a str, opening: &str, closing: &str) -> Vec<&'a str> {
        let calls = code.split(opening).skip(1);
        let calls = calls.filter_map(|rest| rest.split(closing).next());
        calls.filter_map(|call| call.rsplit('"').nth(1)).collect()
    }

    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }

    #[test]
    fn unit_a_value_reads_in_english_as_its_error_names_it() {
        for (name, text) in VALUES {
            assert_eq!(text(), name);
        }
        within(Language::Galician, || {
            assert_eq!(value_text("window size"), "tamaño da xanela");
            assert_eq!(value_text("something new"), "something new");
        });
    }

    #[test]
    fn unit_every_value_the_settings_refuse_has_its_words() {
        let mut refused = Vec::new();
        for code in REFUSING {
            refused.extend(named(code, "ensure!(", ");"));
            refused.extend(named(code, "Invalid(\"", ")"));
        }
        assert!(refused.len() >= VALUES.len(), "{refused:?}");
        for name in refused {
            assert!(VALUES.iter().any(|(value, _)| *value == name), "{name}");
        }
    }
}

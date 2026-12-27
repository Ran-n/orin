/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:21.535012
+ Revised: 	2026/12/27 04:09:21.535012
*/

//! Settings › Agents › Launch.

orin_i18n::texts! {
    launch { "Launch", "Inicio" }
    launch_help {
        "Environment variables each agent starts with, and a program to start it through, such as a sandbox or direnv exec. Used the next time this agent starts. Kept in plain text in the settings file and never synced; keep API keys in the agent's own settings.",
        "As variables de contorno coas que se inicia cada axente e un programa a través do que inicialo, como unha sandbox ou direnv exec. Úsanse a próxima vez que se inicie o axente. Gárdanse en texto simple no ficheiro de axustes e nunca se sincronizan; garda as claves de API nos axustes do propio axente."
    }
    add_variable { "Add variable", "Engadir variable" }
    remove_variable { "Remove this variable", "Quitar esta variable" }
    /// In the empty fields of a variable, as the next one.
    name { "Name", "Nome" }
    value { "Value", "Valor" }
    /// Beside the field of the program the agent is started through.
    launch_through { "Launch through", "Iniciar mediante" }
    /// In that field while it is empty.
    program_path { "Program path", "Ruta do programa" }
    no_such_program { "No such program", "Non existe ese programa" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

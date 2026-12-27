/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:04:03.802617
+ Revised: 	2026/12/27 04:22:18.322966
*/

//! Settings › Accounts: each agent's sign-in, and the folders searched for the agents' tools.

orin_i18n::texts! {
    agent_accounts { "Agent accounts", "Contas dos axentes" }
    about_agent_accounts {
        "Each agent signs in with its own command-line tool. Orin shows what each one reports and can start its sign-in in the terminal.",
        "Cada axente inicia sesión coa súa propia ferramenta de liña de comandos. Orin amosa o que di cada unha e pode abrir o inicio de sesión no terminal."
    }
    checking { "Checking…", "Comprobando…" }
    /// The button; other texts here name it.
    check_again { "Check again", "Comprobar de novo" }
    about_check_again {
        "Ask each agent for its sign-in status again",
        "Preguntarlle de novo a cada axente polo estado da súa sesión"
    }
    not_checked { "Not checked yet", "Aínda sen comprobar" }
    signed_in { "Signed in", "Con sesión iniciada" }
    /// Also under an engine's name in the model picker.
    not_signed_in { "Not signed in", "Sen sesión iniciada" }
    status_unknown { "Status unknown", "Estado descoñecido" }
    /// Beside "Status unknown", when the check itself broke.
    check_failed {
        "The check failed unexpectedly. Check again.",
        "A comprobación fallou inesperadamente. Comproba de novo."
    }
    command_missing(command) {
        "The `{command}` command is not installed",
        "O comando `{command}` non está instalado"
    }
    install_guide { "Install guide", "Guía de instalación" }
    about_install_guide(agent) {
        "Open the {agent} installation guide in your browser",
        "Abrir a guía de instalación de {agent} no navegador"
    }
    sign_in { "Sign in", "Iniciar sesión" }
    sign_in_again { "Sign in again", "Iniciar sesión de novo" }
    /// Why Sign in is greyed out, or what it runs; as the five after it.
    sign_in_needs_project {
        "Open a project first: the sign-in runs in the terminal",
        "Abre antes un proxecto: o inicio de sesión faise no terminal"
    }
    sign_in_unchecked {
        "Its command hasn't been looked for yet: choose Check again",
        "Aínda non se buscou o seu comando: escolle Comprobar de novo"
    }
    sign_in_unsafe_path {
        "Its path contains %, so run its sign-in yourself in the terminal",
        "A súa ruta contén %, así que inicia ti a sesión no terminal"
    }
    sign_in_runs(line) { "Run `{line}` in the terminal", "Executar `{line}` no terminal" }
    sign_in_needs_command(command) {
        "Install the `{command}` command to sign in",
        "Instala o comando `{command}` para iniciar sesión"
    }
    sign_in_command_unknown {
        "Its command couldn't be looked for: choose Check again",
        "Non se puido buscar o seu comando: escolle Comprobar de novo"
    }
    sign_in_refused(command) {
        "The {command} command's path contains %, which the terminal would change. Run its sign-in yourself in the terminal.",
        "A ruta do comando {command} contén %, que o terminal cambiaría. Inicia ti a sesión no terminal."
    }
    sign_out { "Sign out", "Pechar sesión" }
    about_sign_out {
        "Sign this agent out, to sign in with another account",
        "Pechar a sesión deste axente, para iniciala con outra conta"
    }
    sign_out_question(agent) { "Sign out of {agent}?", "Pechar a sesión de {agent}?" }
    sign_out_refused(command) {
        "The {command} command's path contains %, which the terminal would change. Run its sign-out yourself in the terminal.",
        "A ruta do comando {command} contén %, que o terminal cambiaría. Pecha ti a sesión no terminal."
    }
    /// Gemini CLI has no sign-out command.
    gemini_sign_out {
        "To sign out of Gemini CLI, delete ~/.gemini/oauth_creds.json",
        "Para pechar a sesión de Gemini CLI, elimina ~/.gemini/oauth_creds.json"
    }
    tool_folders { "Tool folders", "Cartafoles de ferramentas" }
    about_tool_folders {
        "Orin runs the agents' command-line tools, not their VS Code extensions, and needs Node.js to run their adapters. If a tool is installed outside the usual places, add the folder that contains claude, codex, gemini, or npx.",
        "Orin executa as ferramentas de liña de comandos dos axentes, non as súas extensións de VS Code, e precisa Node.js para executar os seus adaptadores. Se unha ferramenta está instalada fóra dos lugares habituais, engade o cartafol que contén claude, codex, gemini ou npx."
    }
    add_tool_folder { "Add tool folder…", "Engadir cartafol…" }
    about_add_tool_folder {
        "Add a folder to search for agent tools",
        "Engadir un cartafol onde buscar as ferramentas dos axentes"
    }
    remove_one_first {
        "Remove a folder before adding another",
        "Quita un cartafol antes de engadir outro"
    }
    remove_tool_folder { "Remove this tool folder", "Quitar este cartafol de ferramentas" }
    /// In the system's folder picker.
    choose_tool_folder {
        "Choose the folder containing your agent CLI or Node.js (npx)",
        "Escolle o cartafol que contén a CLI do teu axente ou Node.js (npx)"
    }
    folder_picker_failed {
        "The folder picker could not open. Try again.",
        "Non se puido abrir o selector de cartafoles. Téntao de novo."
    }
    unusable_folder_name {
        "This folder's name can't be used in a search path. Choose another folder.",
        "O nome deste cartafol non se pode usar nunha ruta de busca. Escolle outro cartafol."
    }
    tool_folders_full(limit) {
        "Orin keeps up to {limit} tool folders. Remove one before adding another.",
        "Orin garda ata {limit} cartafoles de ferramentas. Quita un antes de engadir outro."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

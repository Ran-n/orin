/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:43:34.391168
+ Revised: 	2026/12/27 03:43:34.391168
*/

//! An agent's sign-in, and what is missing to start it.

orin_i18n::texts! {
    check_unfinished {
        "The status check could not finish. Try again after checking the CLI.",
        "Non se puido completar a comprobación do estado. Revisa a CLI e téntao de novo."
    }
    check_not_started {
        "The status command could not be started.",
        "Non se puido iniciar o comando de estado."
    }
    check_unreadable {
        "The status command returned unreadable text.",
        "O comando de estado devolveu un texto ilexible."
    }
    check_failed {
        "The check failed unexpectedly.",
        "A comprobación fallou inesperadamente."
    }
    claude_unreadable {
        "Claude Code reported a status Orin could not read.",
        "Claude Code deu un estado que Orin non puido ler."
    }
    codex_failed {
        "Codex could not report its sign-in. Run `codex login status` in the terminal to see why.",
        "Codex non puido dicir se ten a sesión iniciada. Executa `codex login status` no terminal para ver por que."
    }
    no_home {
        "Your home folder could not be found.",
        "Non se atopou o teu cartafol persoal."
    }
    /// How Gemini CLI is signed in, beside its status.
    api_key { "API key", "Clave de API" }
    /// How Gemini CLI is signed in, beside its status.
    google_account { "Google account", "Conta de Google" }
    install_claude {
        "Install Node.js so Orin can fetch Claude's adapter, then sign in with Claude Code.",
        "Instala Node.js para que Orin poida descargar o adaptador de Claude, e despois inicia sesión con Claude Code."
    }
    install_codex {
        "Install Node.js so Orin can fetch Codex's adapter, then sign in with Codex.",
        "Instala Node.js para que Orin poida descargar o adaptador de Codex, e despois inicia sesión con Codex."
    }
    install_gemini {
        "Install Node.js so Orin can fetch Gemini CLI, then sign in with Gemini CLI.",
        "Instala Node.js para que Orin poida descargar Gemini CLI, e despois inicia sesión con Gemini CLI."
    }
    /// The hint is one of the three above.
    not_on_path(program, hint) {
        "{program} is not on PATH and Node.js (npx) isn't installed to fetch it. {hint}",
        "{program} non está no PATH e Node.js (npx) non está instalado para descargalo. {hint}"
    }
    /// The wrapper set to start an agent through isn't there.
    no_such_program(program) { "No such program: {program}", "Non existe ese programa: {program}" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

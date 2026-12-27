/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:04:03.890555
+ Revised: 	2026/12/27 04:04:03.890555
*/

//! What a conversation says around the messages: what an empty one shows, its fold lines, the
//! agent's plan, and its move to another engine.

orin_i18n::texts! {
    /// Where nothing has been said yet, as the four after it.
    starting {
        "Starting the agent. The first start can take a minute while its adapter is fetched.",
        "Iniciando o axente. A primeira vez pode tardar un minuto, mentres se descarga o seu adaptador."
    }
    no_messages {
        "Give this agent a task. Its progress, questions, and tool activity will appear here.",
        "Encárgalle unha tarefa a este axente. Aquí aparecerán o seu progreso, as súas preguntas e a actividade das ferramentas."
    }
    sign_in_first {
        "This agent needs you to sign in before it can start.",
        "Este axente precisa que inicies sesión antes de comezar."
    }
    /// Also the empty message box.
    ended {
        "This session has ended. Start a new agent to go on.",
        "Esta sesión rematou. Inicia un axente novo para continuar."
    }
    failed {
        "This session ended before it began. The reason is shown below.",
        "Esta sesión rematou antes de comezar. O motivo amósase abaixo."
    }
    /// The greeting of an empty chat, and the note under it.
    ask_anything { "Ask Orin anything", "Pregúntalle a Orin o que queiras" }
    about_chat {
        "This chat belongs to no project. Orin works in a scratch folder of its own and asks before it changes any file.",
        "Esta conversa non pertence a ningún proxecto. Orin traballa nun cartafol temporal propio e pregunta antes de cambiar calquera ficheiro."
    }
    /// The page before any session runs.
    what_to_create { "What will you create?", "Que vas crear?" }
    start_orin {
        "Start Orin and give it an intention.",
        "Inicia Orin e dálle instrucións."
    }
    open_project {
        "Open a project, then start Orin to carry it forward.",
        "Abre un proxecto e inicia Orin para facelo avanzar."
    }
    about_setup {
        "Orin runs on Claude Code, Codex or Gemini CLI: install one of them and Node.js, then sign in.",
        "Orin funciona con Claude Code, Codex ou Gemini CLI: instala un deles e Node.js, e despois inicia sesión."
    }
    start_session { "Start an Orin session", "Iniciar unha sesión de Orin" }
    set_up_agents { "Set up agents", "Configurar axentes" }
    open_accounts { "Open Settings › Accounts", "Abrir Axustes › Contas" }
    /// Under a long message of the user's.
    show_more { "Show more", "Amosar máis" }
    show_less { "Show less", "Amosar menos" }
    thinking { "Thinking…", "Pensando…" }
    /// The fold line of the agent's reasoning.
    thought { "Thought", "Pensou" }
    thought_for(seconds) { "Thought for {seconds}s", "Pensou durante {seconds} s" }
    /// The fold line of a turn's hidden steps.
    steps(count: number) { "{count} step" | "{count} steps", "{count} paso" | "{count} pasos" }
    /// The tool call under way, in the place of the count of steps. The kind is one of the tools'
    /// (`tools.rs`), such as "Execute".
    running(kind) { "Running {kind}", "En marcha · {kind}" }
    running_on(kind, target) { "Running {kind}: {target}", "En marcha · {kind}: {target}" }
    plan(done, total) { "Plan · {done} of {total} done", "Plan · {done} de {total} feitos" }
    /// The button beside why a move to another engine failed.
    retry { "Retry", "Tentar de novo" }
    about_retry {
        "Try moving the conversation to that model again",
        "Tentar de novo levar a conversa a ese modelo"
    }
    /// Beside the message box while the conversation moves; the chip's tooltip says it without "…".
    switching(model) { "Switching to {model}…", "Cambiando a {model}…" }
    switching_to(model) { "Switching to {model}", "Cambiando a {model}" }
    /// The notice in a session that Orin's restart cut off.
    interrupted {
        "Orin restarted during this step. Send a message to go on",
        "Orin reiniciouse durante este paso. Envía unha mensaxe para continuar"
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

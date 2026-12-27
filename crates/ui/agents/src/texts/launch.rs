/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:04:03.995538
+ Revised: 	2026/12/27 04:04:03.995538
*/

//! Starting a session and choosing its engine and model: what stands in the way, and what failed.

orin_i18n::texts! {
    /// Why a start is greyed out, as those up to `starting_another`; the banner ends it with a
    /// full stop.
    no_engine { "No agent is set up", "Non hai ningún axente configurado" }
    checking_sign_ins {
        "Checking which agents are signed in",
        "Comprobando en que axentes tes a sesión iniciada"
    }
    no_chats_folder {
        "Orin could not find its data folder to keep chats in",
        "Orin non atopou o seu cartafol de datos para gardar as conversas"
    }
    too_many(limit) {
        "{limit} agents are open, the most at once. Close one first",
        "Hai {limit} axentes abertos, o máximo á vez. Pecha un antes"
    }
    closing { "Orin is closing", "Orin estase a pechar" }
    open_project_first { "Open a project first", "Abre antes un proxecto" }
    project_opening { "The project is still opening", "O proxecto aínda se está a abrir" }
    starting_another { "Another agent is starting", "Estase a iniciar outro axente" }
    set_one_up {
        "No agent is set up. Open Settings › Accounts to set one up.",
        "Non hai ningún axente configurado. Abre Axustes › Contas para configurar un."
    }
    /// The hint says how to install it.
    engine_missing(engine, hint) {
        "{engine} isn't installed. {hint}",
        "{engine} non está instalado. {hint}"
    }
    /// Under an engine's name in the model picker.
    not_installed { "Not installed", "Sen instalar" }
    sign_in_to(engine) {
        "Sign in to {engine} in Settings › Accounts",
        "Inicia sesión en {engine} desde Axustes › Contas"
    }
    not_started(engine, reason) {
        "{engine} could not start: {reason}",
        "{engine} non se puido iniciar: {reason}"
    }
    /// A reason in the text above, as the next one.
    chat_folder_not_made(reason) {
        "The chat's folder could not be made: {reason}",
        "Non se puido crear o cartafol da conversa: {reason}"
    }
    stopped_unexpectedly {
        "the operation stopped unexpectedly",
        "a operación parou inesperadamente"
    }
    /// Under a ready engine's name in the model picker, as the next one.
    reading_models { "Reading models…", "Lendo os modelos…" }
    models_unread { "Couldn't read models", "Non se leron os modelos" }
    reading_models_of(engine) {
        "Orin is reading {engine}'s models",
        "Orin está a ler os modelos de {engine}"
    }
    models_unread_of(engine, reason) {
        "Orin couldn't read {engine}'s models: {reason}",
        "Orin non puido ler os modelos de {engine}: {reason}"
    }
    /// Why another engine's model can't be chosen now, as the two after it.
    wait_for_agent { "Wait until the agent finishes", "Agarda a que remate o axente" }
    switch_under_way {
        "Wait until the switch to the other model finishes",
        "Agarda a que remate o cambio ao outro modelo"
    }
    images_attached {
        "Send or remove the attached images before choosing another engine's model.",
        "Envía ou quita as imaxes anexadas antes de escoller o modelo doutro motor."
    }
    /// The tooltips of the model, effort and mode chips. The option is as the agent names it.
    choose(option) { "Choose the {option}", "Escoller: {option}" }
    session_over { "This session has ended", "Esta sesión rematou" }
    change_once_ready(option) {
        "{option} can change once the agent is ready",
        "{option}: pódese cambiar cando o axente estea listo"
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

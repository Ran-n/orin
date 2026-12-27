/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:43:34.531690
+ Revised: 	2026/12/27 03:43:34.531690
*/

//! Moving a conversation to another engine, and looking at the models an engine offers.

orin_i18n::texts! {
    /// Stands for the reason in the texts that end with one.
    no_reason { "no reason given", "sen indicar o motivo" }
    model_refused(engine, reason) {
        "{engine} didn't take the model: {reason}",
        "{engine} non aceptou o modelo: {reason}"
    }
    switch_late(seconds) {
        "The other engine wasn't ready within {seconds} s.",
        "O outro motor non estivo listo en {seconds} s."
    }
    conversation_refused(engine, reason) {
        "{engine} couldn't take the conversation: {reason}",
        "{engine} non puido recibir a conversa: {reason}"
    }
    not_started(engine, reason) {
        "{engine} could not start: {reason}",
        "{engine} non se puido iniciar: {reason}"
    }
    sign_in_first(engine) {
        "{engine} isn't signed in. Sign in in Settings › Accounts, then try again.",
        "{engine} non ten a sesión iniciada. Inicia sesión en Axustes › Contas e téntao de novo."
    }
    stopped_early(engine) {
        "{engine} stopped before it was ready.",
        "{engine} parou antes de estar listo."
    }
    look_without_folder {
        "The folder for a look at the models could not be made.",
        "Non se puido crear o cartafol para consultar os modelos."
    }
    look_late(engine, seconds) {
        "{engine} didn't list its models within {seconds} s.",
        "{engine} non deu a lista dos seus modelos en {seconds} s."
    }
    look_signed_out(engine) { "{engine} isn't signed in.", "{engine} non ten a sesión iniciada." }
    look_failed(engine, reason) {
        "{engine} ended before it listed its models: {reason}",
        "{engine} rematou antes de dar a lista dos seus modelos: {reason}"
    }
    look_stopped(engine) {
        "The look at {engine}'s models was stopped.",
        "Parouse a consulta dos modelos de {engine}."
    }
    no_models(engine) {
        "{engine} offers no choice of model.",
        "{engine} non permite escoller modelo."
    }
    look_while_quitting {
        "Orin is quitting, so the models aren't looked at.",
        "Orin está a pecharse, así que non se consultan os modelos."
    }
    look_panicked(engine) {
        "The look at {engine}'s models stopped unexpectedly.",
        "A consulta dos modelos de {engine} parou inesperadamente."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

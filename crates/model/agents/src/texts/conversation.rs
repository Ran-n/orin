/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:43:34.484802
+ Revised: 	2026/12/27 04:19:14.947579
*/

//! Orin's own words inside a conversation: its notes, and what stands for content it can't show.

orin_i18n::texts! {
    /// Where a long text was cut.
    cut_mark { "… (shortened by Orin)", "… (acurtado por Orin)" }
    /// The first line of a session gone on with, whose messages the agent keeps.
    resumed {
        "Continued from an earlier session; its messages aren't shown here",
        "Continúa unha sesión anterior; as súas mensaxes non se amosan aquí"
    }
    /// The conversation goes on in a session that starts with no memory of it.
    new_session {
        "Signed in again. The agent started a new session and doesn't remember the conversation above.",
        "Iniciaches sesión de novo. O axente abriu unha sesión nova e non lembra a conversa de arriba."
    }
    /// The conversation moved to another engine, named by its models.
    switched(engine) { "Switched to {engine}", "Cambiouse a {engine}" }
    switched_to_model(model, engine) {
        "Switched to {model} · {engine}",
        "Cambiouse a {model} · {engine}"
    }
    /// The title of a permission request that brings none.
    permission_title {
        "Agent operation requires permission",
        "Unha operación do axente require permiso"
    }
    /// The option that chooses the model.
    model { "Model", "Modelo" }
    /// The option that chooses how long the agent thinks.
    effort { "Effort", "Esforzo" }
    /// The option that chooses how freely the agent acts.
    mode { "Mode", "Modo" }
    /// The line selected in an open file, in the message box.
    line(number) { "line {number}", "liña {number}" }
    lines(first, last) { "lines {first}–{last}", "liñas {first}–{last}" }
    /// The name of a linked resource that has none.
    resource { "Resource", "Recurso" }
    resource_at(address) { "[Resource: {address}]", "[Recurso: {address}]" }
    resource_unknown { "[Resource: unknown]", "[Recurso: descoñecido]" }
    /// The kind is ACP's, such as `image`.
    unsupported(kind) { "[Unsupported {kind} content]", "[Contido de tipo {kind} non admitido]" }
    malformed { "[Malformed agent content]", "[Contido do axente malformado]" }
    terminal(id) { "[Agent terminal: {id}]", "[Terminal do axente: {id}]" }
    terminal_unknown { "[Agent terminal: unknown]", "[Terminal do axente: descoñecido]" }
    unsupported_tool { "[Unsupported tool content]", "[Contido de ferramenta non admitido]" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

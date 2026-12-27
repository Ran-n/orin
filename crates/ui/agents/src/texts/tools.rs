/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:04:04.172370
+ Revised: 	2026/12/27 04:04:04.172370
*/

//! An agent's tool calls: their kinds and states, what they took and gave back, and the answers to a
//! permission request.

orin_i18n::texts! {
    /// A call's kind, in bold before what it works on.
    read { "Read", "Ler" }
    edit { "Edit", "Editar" }
    delete { "Delete", "Eliminar" }
    r#move { "Move", "Mover" }
    search { "Search", "Buscar" }
    execute { "Execute", "Executar" }
    think { "Think", "Pensar" }
    fetch { "Fetch", "Obter" }
    switch_mode { "Switch_mode", "Cambiar de modo" }
    other { "Other", "Outra" }
    /// A call that says neither its kind nor a title.
    tool { "Tool", "Ferramenta" }
    /// How a call goes, in its tooltip.
    done { "Done", "Feito" }
    failed { "Failed", "Fallou" }
    running { "Running", "En marcha" }
    waiting { "Waiting", "Agardando" }
    stopped { "Stopped before it finished", "Parou antes de rematar" }
    activity { "Activity", "Actividade" }
    /// What a call took and gave back, in a narrow column.
    input { "IN", "ENTRADA" }
    output { "OUT", "SAÍDA" }
    searched_in(pattern, path) { "{pattern} in {path}", "{pattern} en {path}" }
    /// Under a folded output or diff, as the next one.
    more_lines(count: number) {
        "{count} more line · click to show" | "{count} more lines · click to show",
        "{count} liña máis · preme para vela" | "{count} liñas máis · preme para velas"
    }
    more_text { "More text · click to show", "Máis texto · preme para velo" }
    /// After the first files and commands of a permission request.
    more_details(hidden) { "… and {hidden} more", "… e {hidden} máis" }
    decline { "Decline", "Denegar" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

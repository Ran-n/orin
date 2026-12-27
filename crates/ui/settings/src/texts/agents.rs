/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:20.351238
+ Revised: 	2026/12/27 04:17:07.013304
*/

//! Settings › Agents: what goes with a message, how it is sent, and what is kept of past sessions.

orin_i18n::texts! {
    leave_out_ignored { "Leave out files Git ignores", "Omitir os ficheiros que Git ignora" }
    leave_out_ignored_help {
        "When you type @ in the message box to mention a file, the list leaves out what .gitignore and Git's other exclude files name, such as build output. Off lists them too.",
        "Cando escribes @ na caixa de mensaxes para mencionar un ficheiro, a lista omite o que indican .gitignore e os outros ficheiros de exclusión de Git, como o resultado da compilación. Se o desactivas, tamén aparecen."
    }
    send_open_file { "Send the open file with messages", "Enviar o ficheiro aberto coas mensaxes" }
    send_open_file_help {
        "Each message tells the agent which file is open in the editor, shown above the message box before you send. Press its × to leave it out of one message.",
        "Cada mensaxe dille ao axente que ficheiro está aberto no editor; amósase enriba da caixa de mensaxes antes de enviar. Preme o seu × para omitilo nunha mensaxe."
    }
    send_selection {
        "Send the selected lines with messages",
        "Enviar as liñas seleccionadas coas mensaxes"
    }
    send_selection_help {
        "The lines selected in the open file go with the message too, their text and line numbers (only the numbers past 64 KiB).",
        "As liñas seleccionadas no ficheiro aberto tamén van coa mensaxe, co seu texto e os números de liña (só os números se pasan de 64 KiB)."
    }
    send_with { "Send with", "Enviar con" }
    /// `chord` is Ctrl+Enter, or Cmd+Enter on a Mac.
    send_with_help(chord) {
        "Enter sends and Shift+Enter adds a line; or {chord} sends and Enter adds a line, for writing long messages.",
        "Enter envía e Shift+Enter engade unha liña; ou {chord} envía e Enter engade unha liña, para escribir mensaxes longas."
    }
    escape_stops { "Escape stops the agent", "Parar o axente con Escape" }
    /// "Stop" is the button of that name.
    escape_stops_help {
        "Escape in the message box stops the agent while it works, as Stop does, and declines the request it waits on. A menu open in the box closes first.",
        "Escape na caixa de mensaxes detén o axente mentres traballa, como fai Parar, e rexeita a petición pola que agarda. Se hai un menú aberto na caixa, péchase primeiro."
    }
    after_restart {
        "Continue interrupted work after a restart",
        "Continuar o traballo interrompido tras reiniciar"
    }
    after_restart_help {
        "When Orin restarts, the sessions open in the project come back. One that was in the middle of a step is asked to continue where it left off; off, it waits for your next message.",
        "Cando Orin se reinicia, volven as sesións abertas no proxecto. A que estaba no medio dun paso recibe a petición de continuar onde o deixou; se o desactivas, agarda pola túa seguinte mensaxe."
    }
    context_from { "Show context use from", "Amosar o uso do contexto desde" }
    /// "Send" is the button of that name.
    context_from_help {
        "A ring beside Send shows how full the agent's context is once it passes this share, for agents that report it. Near full, run the agent's /compact or start a new session.",
        "Un anel a carón de Enviar amosa o cheo que está o contexto do axente cando pasa desta porcentaxe, nos axentes que o indican. Cando estea case cheo, executa o /compact do axente ou inicia unha sesión nova."
    }
    hide_history { "Hide sessions from history after", "Agochar do historial as sesións tras" }
    /// "+ New agent" is the button of that name.
    hide_history_help {
        "The history button beside + New agent lists the project's past sessions. One not used for this long leaves the list; the agent keeps its conversation.",
        "O botón do historial, a carón de + Novo axente, lista as sesións pasadas do proxecto. A que leve este tempo sen usarse sae da lista; o axente conserva a conversa."
    }
    never { "Never", "Nunca" }
    days(count: number) { "{count} day" | "{count} days", "{count} día" | "{count} días" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

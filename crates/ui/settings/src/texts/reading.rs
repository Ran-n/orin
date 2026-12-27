/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:23.349362
+ Revised: 	2026/12/27 04:09:23.349362
*/

//! Settings › Agents' choices about reading a conversation.

orin_i18n::texts! {
    scroll_on_send { "Scroll to the end when sending", "Ir ao final ao enviar" }
    scroll_on_send_help {
        "Sending a message shows the end of the conversation and follows the reply, wherever you had scrolled to. Off, the conversation stays where it was.",
        "Ao enviar unha mensaxe amósase o final da conversa e séguese a resposta, esteas onde esteas. Se o desactivas, a conversa queda onde estaba."
    }
    pin_message { "Pin the message above its reply", "Fixar a mensaxe enriba da resposta" }
    pin_message_help {
        "While you read a reply whose message has scrolled out of view, the message stays at the top of the conversation, cut to two lines; a click on it scrolls back to it.",
        "Mentres les unha resposta coa mensaxe xa fóra da vista, a mensaxe queda na parte superior da conversa, recortada a dúas liñas; ao premer nela, volves a onde está."
    }
    focus_view {
        "Focus view: only messages and replies",
        "Vista de concentración: só mensaxes e respostas"
    }
    /// `key` is the default one; "12 steps" is what the folded line reads.
    focus_view_help(key) {
        "Each turn's tool calls, reasoning and notices fold into one line, \"12 steps\", or what runs now while the agent works; a click opens them. {key} or the conversation's … menu switch it too.",
        "As chamadas a ferramentas, o razoamento e os avisos de cada quenda redúcense a unha liña, «12 pasos», ou ao que está en marcha mentres o axente traballa; ao premela, desprégase. Tamén se cambia con {key} ou no menú … da conversa."
    }
    save_before_send {
        "Save open files before sending",
        "Gardar os ficheiros abertos antes de enviar"
    }
    save_before_send_help {
        "Before a message goes to an agent, every open file of the project with unsaved edits is saved, so the agent reads what you see. A file changed on disk since you opened it holds the message until you save or reload it.",
        "Antes de que unha mensaxe vaia a un axente, gárdanse todos os ficheiros abertos do proxecto con cambios sen gardar, para que o axente lea o mesmo ca ti. Se un ficheiro cambiou no disco desde que o abriches, a mensaxe agarda ata que o gardes ou o recargues."
    }
    message_times { "Show message times", "Amosar a hora das mensaxes" }
    /// "Today" and "Yesterday" are what those lines read.
    message_times_help {
        "Each message shows when it was sent, and a line marks each new day (Today, Yesterday, or the date). Off, neither is drawn.",
        "Cada mensaxe amosa cando se enviou, e unha liña marca cada día novo (Hoxe, Onte ou a data). Se o desactivas, non se amosa nada diso."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

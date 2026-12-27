/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:30.484155
+ Revised: 	2026/12/27 04:09:30.484155
*/

//! What holds up closing a window, a project or a chat, and the ways on; a chat window's name.

orin_i18n::texts! {
    /// The button it names is the next text, here and in the one after.
    unsaved_edits {
        "This file has unsaved edits. Save it before closing, or choose Discard & close.",
        "Este ficheiro ten cambios sen gardar. Gárdao antes de pechar, ou escolle Descartar e pechar."
    }
    discard { "Discard & close", "Descartar e pechar" }
    saving {
        "Orin closes once the file is saved. Choose Discard & close to close without waiting.",
        "Orin pecharase cando se garde o ficheiro. Escolle Descartar e pechar para non agardar."
    }
    working_agents {
        "An agent is working. Wait for it, or choose Stop agents & continue to close the project.",
        "Hai un axente traballando. Agarda por el, ou escolle Parar axentes e continuar para pechar o proxecto."
    }
    stop_agents { "Stop agents & continue", "Parar axentes e continuar" }
    dismiss { "Dismiss", "Agochar" }

    /// What a chat is called until something is said in it.
    chat { "Chat", "Conversa" }
    /// The title a chat window opens with.
    chat_window { "Orin — Chat", "Orin — Conversa" }
    chat_working {
        "Orin is still working on this chat. Closing the window ends it.",
        "Orin aínda está a traballar nesta conversa. Se pechas a xanela, remata."
    }
    chat_unsent {
        "This chat has a message not sent yet. Closing the window ends the chat.",
        "Esta conversa ten unha mensaxe sen enviar. Se pechas a xanela, a conversa remata."
    }
    end_chat { "End chat", "Rematar conversa" }
    keep_chatting { "Keep chatting", "Seguir conversando" }
    no_chat_window {
        "The chat's window could not open, so the chat was ended.",
        "Non se puido abrir a xanela da conversa, así que a conversa rematou."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

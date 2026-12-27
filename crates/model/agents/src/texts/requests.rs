/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:43:34.628753
+ Revised: 	2026/12/27 03:43:34.628753
*/

//! Why a message, an image, a choice or an answer can't be sent, or was refused.

orin_i18n::texts! {
    empty_message {
        "Write a message before sending it.",
        "Escribe unha mensaxe antes de enviala."
    }
    message_too_long {
        "This message is over the 128 KiB limit. Shorten it, or put the text in a file and name the file.",
        "Esta mensaxe supera o límite de 128 KiB. Acúrtaa, ou pon o texto nun ficheiro e indica o seu nome."
    }
    not_ready_for_message {
        "The agent is not ready for a new message.",
        "O axente non está listo para unha mensaxe nova."
    }
    /// The conversation another engine held.
    not_ready_for_conversation {
        "The agent is not ready for the conversation so far.",
        "O axente non está listo para recibir a conversa ata agora."
    }
    already_handling {
        "The agent is already handling a message.",
        "O axente xa está a atender unha mensaxe."
    }
    not_ready { "Agent session is not ready.", "A sesión do axente non está lista." }
    not_ready_yet {
        "The agent session is not ready yet.",
        "A sesión do axente aínda non está lista."
    }
    busy {
        "Agent input is busy; retry after it catches up.",
        "A entrada do axente está ocupada; téntao de novo cando se poña ao día."
    }
    stopped { "This agent session has stopped.", "Esta sesión do axente está parada." }
    ended { "The agent session has ended.", "A sesión do axente rematou." }
    nothing_to_cancel {
        "There is no active agent turn to cancel.",
        "Non hai ningunha quenda do axente que cancelar."
    }
    already_cancelling {
        "Cancellation is already pending.",
        "A cancelación xa está en curso."
    }
    option_gone {
        "The agent no longer offers this option.",
        "O axente xa non ofrece esta opción."
    }
    option_not_offered {
        "The agent does not offer this option.",
        "O axente non ofrece esta opción."
    }
    /// A value of an option, such as one of its models.
    choice_not_offered {
        "The agent does not offer this choice.",
        "O axente non ofrece este valor."
    }
    permission_gone {
        "This permission is no longer pending.",
        "Este permiso xa non está pendente."
    }
    permission_request_gone {
        "This permission request is no longer pending.",
        "Esta petición de permiso xa non está pendente."
    }
    permission_not_offered {
        "This permission option was not offered by the agent.",
        "O axente non ofreceu esta opción de permiso."
    }
    not_waiting_for_sign_in {
        "This agent is not waiting for authentication.",
        "Este axente non está a agardar ningunha autenticación."
    }
    method_not_offered {
        "The agent did not offer this authentication method.",
        "O axente non ofreceu este método de autenticación."
    }
    sign_in_required {
        "Authentication required. Sign in using the agent's own CLI, then restart this session.",
        "Cómpre autenticarse. Inicia sesión coa CLI do propio axente e despois reinicia esta sesión."
    }
    refused {
        "This request is not available. Check the agent's sign-in and selected options, then try again.",
        "Esta petición non está dispoñible. Comproba o inicio de sesión do axente e as opcións escollidas, e téntao de novo."
    }
    selection_not_taken(engine) {
        "{engine} doesn't take file text in a message; the selected lines can't be sent this way.",
        "{engine} non admite texto de ficheiros nas mensaxes; as liñas seleccionadas non se poden enviar así."
    }
    selection_too_long {
        "The selection is over the 64 KiB limit; send its line numbers instead.",
        "A selección supera o límite de 64 KiB; envía só os seus números de liña."
    }
    not_an_image {
        "Only PNG, JPEG, GIF and WebP images can be attached.",
        "Só se poden anexar imaxes PNG, JPEG, GIF e WebP."
    }
    image_too_big { "Images can be at most 5 MB.", "As imaxes poden ter como máximo 5 MB." }
    too_many_images { "A message can hold 20 images.", "Unha mensaxe pode levar 20 imaxes." }
    images_too_big_together {
        "A message's images can add up to 20 MB.",
        "As imaxes dunha mensaxe poden sumar ata 20 MB."
    }
    images_not_taken(engine) { "{engine} doesn't take images.", "{engine} non admite imaxes." }
    /// The reason is the system's.
    image_unreadable(file, reason) {
        "Couldn't read {file}: {reason}",
        "Non se puido ler {file}: {reason}"
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

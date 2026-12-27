/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:04:04.047100
+ Revised: 	2026/12/27 04:22:18.413405
*/

//! The message box: what it reads while empty, its buttons and menus, what goes with a message, and
//! the queue above it.

orin_i18n::texts! {
    /// The empty box, as the four after it.
    intention { "Give this agent an intention…", "Dálle instrucións a este axente…" }
    draft_enter {
        "Write your next message. Enter queues it until the agent is ready.",
        "A seguinte mensaxe: Enter pona na cola ata que remate."
    }
    draft_ctrl_enter {
        "Write your next message. Ctrl+Enter queues it until the agent is ready.",
        "A seguinte mensaxe: Ctrl+Enter pona na cola ata que remate."
    }
    draft_cmd_enter {
        "Write your next message. Cmd+Enter queues it until the agent is ready.",
        "A seguinte mensaxe: Cmd+Enter pona na cola ata que remate."
    }
    sign_in_to_send {
        "Sign in to send this agent a message.",
        "Inicia sesión para enviarlle unha mensaxe a este axente."
    }
    hint_enter {
        "Enter to send · Shift+Enter for a new line",
        "Enter para enviar · Shift+Enter para unha liña nova"
    }
    hint_ctrl_enter {
        "Ctrl+Enter to send · Enter for a new line",
        "Ctrl+Enter para enviar · Enter para unha liña nova"
    }
    hint_cmd_enter {
        "Cmd+Enter to send · Enter for a new line",
        "Cmd+Enter para enviar · Enter para unha liña nova"
    }
    /// The Send button's tooltip; `key` is the key that sends.
    send(key) { "Send ({key})", "Enviar ({key})" }
    queue(key) {
        "Queue ({key}): sent when the agent is ready",
        "Poñer na cola ({key}): envíase cando o axente estea listo"
    }
    stop { "Stop", "Parar" }
    about_stop { "Stop this turn", "Parar esta quenda" }
    stopping { "Stopping…", "Parando…" }
    about_stopping { "The agent is ending this turn", "O axente está a rematar esta quenda" }
    commands { "Commands (/)", "Comandos (/)" }
    no_command(typed) { "No command matches /{typed}", "Ningún comando coincide con /{typed}" }
    finding_files { "Finding files…", "Buscando ficheiros…" }
    no_file { "No file or folder matches", "Non coincide ningún ficheiro nin cartafol" }
    first_files(count) {
        "Only the first {count} files are listed",
        "Só se amosan os primeiros {count} ficheiros"
    }
    attach_images {
        "Attach images (or paste, or drop them here)",
        "Anexar imaxes (ou pégaas ou sóltaas aquí)"
    }
    /// The button in the system's file picker.
    attach { "Attach", "Anexar" }
    picker_failed {
        "The file picker couldn't open. Drop or paste the images instead.",
        "Non se puido abrir o selector de ficheiros. Arrastra ou pega as imaxes."
    }
    /// The name an image pasted into the box gets.
    pasted_image(number, extension) {
        "Pasted image {number}.{extension}",
        "Imaxe pegada {number}.{extension}"
    }
    remove_image(name) { "Remove {name}", "Quitar {name}" }
    /// In place of an image whose file is gone.
    image_unavailable { "Image unavailable", "Imaxe non dispoñible" }
    leave_out(name) {
        "Don't send {name} with this message",
        "Non enviar {name} con esta mensaxe"
    }
    selection_too_long {
        "The selection is too long to send; the agent gets its line numbers",
        "A selección é longa de máis para enviala; o axente recibe os números de liña"
    }
    /// The context meter's tooltip.
    context_used(used, size, percent) {
        "{used} of {size} tokens of context used ({percent}%)",
        "{used} de {size} tokens de contexto usados ({percent}%)"
    }
    context_used_costing(used, size, percent, cost) {
        "{used} of {size} tokens of context used ({percent}%) · {cost} so far",
        "{used} de {size} tokens de contexto usados ({percent}%) · {cost} ata agora"
    }
    /// `usage` is one of the two above.
    context_to_free(usage) {
        "{usage}. Run /compact to free some",
        "{usage}. Executa /compact para liberar espazo"
    }
    /// Beside each message that waits.
    queued { "Queued", "Na cola" }
    queue_full {
        "The queue is full (20 messages). Wait for the agent, or remove one.",
        "A cola está chea (20 mensaxes). Agarda polo axente ou quita unha."
    }
    not_sent {
        "Not sent: the session ended. Edit a message to copy it out.",
        "Sen enviar: a sesión rematou. Edita unha mensaxe para copiala."
    }
    /// "Send" is the button of that name.
    queue_paused {
        "Sending stopped after a refusal. Press Send to go on.",
        "O envío parou porque se rexeitou unha mensaxe. Preme Enviar para continuar."
    }
    edit_queued { "Edit: back into the message box", "Editar: volve á caixa de mensaxes" }
    remove_queued { "Remove without sending", "Quitar sen enviar" }
    queued_images(count: number) {
        "+{count} image" | "+{count} images",
        "+{count} imaxe" | "+{count} imaxes"
    }
    /// The agent can't be asked for anything while it stops, as the three after it.
    stopping_wait {
        "The agent is stopping. Wait before sending another instruction.",
        "O axente está a parar. Agarda antes de enviar outra instrución."
    }
    already_stopping { "The agent is already stopping.", "O axente xa está a parar." }
    agent_stopping { "The agent is stopping.", "O axente está a parar." }
    agent_busy {
        "The agent is busy. Try again in a moment.",
        "O axente está ocupado. Téntao de novo nun momento."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:43:34.436171
+ Revised: 	2026/12/27 03:43:34.436171
*/

//! What goes wrong with an agent's adapter: it can't start, it stops, or it says what Orin can't
//! use.

orin_i18n::texts! {
    cannot_launch {
        "Cannot launch the ACP adapter. Check its installation.",
        "Non se pode iniciar o adaptador ACP. Comproba a súa instalación."
    }
    no_stdin { "Agent stdin was not created.", "Non se creou a entrada (stdin) do axente." }
    no_stdout { "Agent stdout was not created.", "Non se creou a saída (stdout) do axente." }
    no_stderr {
        "Agent stderr was not created.",
        "Non se creou a saída de erros (stderr) do axente."
    }
    no_folder {
        "The agent working directory does not exist.",
        "O cartafol de traballo do axente non existe."
    }
    not_a_folder {
        "The agent working directory is not a directory.",
        "A ruta de traballo do axente non é un cartafol."
    }
    not_unicode {
        "The project path must be valid Unicode for ACP.",
        "A ruta do proxecto ten que ser Unicode válido para ACP."
    }
    unwatched {
        "Orin lost track of the agent's adapter, so the session ended. Start a new session.",
        "Orin perdeu a pista do adaptador do axente, así que a sesión rematou. Abre unha sesión nova."
    }
    message_too_long(limit) {
        "The agent's adapter sent a message over Orin's {limit} MiB limit, so the session ended. Start a new session.",
        "O adaptador do axente enviou unha mensaxe que supera o límite de {limit} MiB de Orin, así que a sesión rematou. Abre unha sesión nova."
    }
    message_cut_off {
        "The agent's adapter stopped in the middle of a message. Check its CLI installation and sign-in, then start a new session.",
        "O adaptador do axente parou á metade dunha mensaxe. Comproba a instalación e o inicio de sesión da súa CLI, e despois abre unha sesión nova."
    }
    message_unreadable {
        "The agent's adapter sent a message Orin can't read, so the session ended. Update the adapter, then start a new session.",
        "O adaptador do axente enviou unha mensaxe que Orin non pode ler, así que a sesión rematou. Actualiza o adaptador e despois abre unha sesión nova."
    }
    input_closed {
        "The agent's adapter stopped accepting messages. Check its CLI installation and sign-in, then start a new session.",
        "O adaptador do axente deixou de aceptar mensaxes. Comproba a instalación e o inicio de sesión da súa CLI, e despois abre unha sesión nova."
    }
    output_closed {
        "The ACP adapter closed its output. Check its CLI installation and sign-in, then start a new session.",
        "O adaptador ACP pechou a súa saída. Comproba a instalación e o inicio de sesión da súa CLI, e despois abre unha sesión nova."
    }
    exited(code) {
        "The ACP adapter exited ({code}). Check its CLI installation and sign-in, then start a new session.",
        "O adaptador ACP rematou ({code}). Comproba a instalación e o inicio de sesión da súa CLI, e despois abre unha sesión nova."
    }
    /// The system ended it, so there is no exit code.
    exited_by_signal {
        "The ACP adapter exited (signal). Check its CLI installation and sign-in, then start a new session.",
        "O adaptador ACP rematou (sinal). Comproba a instalación e o inicio de sesión da súa CLI, e despois abre unha sesión nova."
    }
    not_accepting {
        "The ACP adapter is not accepting messages.",
        "O adaptador ACP non acepta mensaxes."
    }
    late {
        "The ACP adapter did not respond in time. Restart the session after checking the CLI.",
        "O adaptador ACP non respondeu a tempo. Revisa a CLI e reinicia a sesión."
    }
    /// Orin's own thread for the session broke.
    engine_panicked {
        "The agent's session stopped because of an error in Orin. Start a new session.",
        "A sesión do axente parou por un erro de Orin. Abre unha sesión nova."
    }
    state_interrupted {
        "Agent state was interrupted. Start a new session.",
        "O estado do axente quedou interrompido. Abre unha sesión nova."
    }
    unsupported_version {
        "This adapter does not support ACP v1. Install a compatible adapter.",
        "Este adaptador non admite ACP v1. Instala un adaptador compatible."
    }
    no_session_id {
        "The agent's adapter didn't open a session Orin can use. Update the adapter, then start a new session.",
        "O adaptador do axente non abriu unha sesión que Orin poida usar. Actualiza o adaptador e despois abre unha sesión nova."
    }
    invalid_permission {
        "The adapter supplied an invalid permission request; Orin cancelled it.",
        "O adaptador enviou unha petición de permiso non válida; Orin cancelouna."
    }
    permission_without_id {
        "Permission request has no request id.",
        "A petición de permiso non ten identificador."
    }
    unknown_reply {
        "Agent replied with an unknown request id.",
        "O axente respondeu cun identificador de petición descoñecido."
    }
    completed_reply {
        "Agent replied to an unknown or completed request.",
        "O axente respondeu a unha petición descoñecida ou xa rematada."
    }
    no_result {
        "Agent response did not contain a result.",
        "A resposta do axente non trae ningún resultado."
    }
    no_stop_reason {
        "Agent did not provide a prompt stop reason.",
        "O axente non indicou por que rematou a quenda."
    }
    method_without_id {
        "Authentication method has no id.",
        "O método de autenticación non ten identificador."
    }
    method_id_too_long {
        "Authentication method has an overlong id.",
        "O identificador do método de autenticación é longo de máis."
    }
    method_without_name {
        "Authentication method has no name.",
        "O método de autenticación non ten nome."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

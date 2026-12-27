/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:40:22.221086
+ Revised: 	2026/12/27 03:40:22.221086
*/

//! What the terminal says, in every language Orin speaks: while no shell runs, and when one can't
//! start, take what is typed, or stop.

orin_i18n::texts! {
    /// In the empty panel, as the two after it.
    start_a_shell {
        "Start a shell to run tests, inspect your environment, or build the project.",
        "Inicia un shell para executar probas, examinar o teu contorno ou compilar o proxecto."
    }
    open_a_project {
        "Open a project to start a shell in its folder.",
        "Abre un proxecto para iniciar un shell no seu cartafol."
    }
    starting { "Starting the shell…", "Iniciando o shell…" }
    start_failed {
        "The terminal could not start. Check that your system shell is available.",
        "Non se puido iniciar o terminal. Comproba que o shell do sistema está dispoñible."
    }
    stop_failed {
        "The shell could not stop cleanly. Close Orin before starting more work.",
        "Non se puido parar ben o shell. Pecha Orin antes de comezar máis traballo."
    }
    /// `line` is the command that wasn't typed, here and in the two after it.
    running_a_program(line) {
        "The terminal is running a program. Run {line} there once it ends.",
        "O terminal está a executar un programa. Executa {line} alí cando remate."
    }
    busy_unknown(line) {
        "Orin couldn't tell whether the terminal is running a program, so it typed nothing. Run {line} there yourself.",
        "Orin non puido saber se o terminal está a executar un programa, así que non escribiu nada. Executa ti {line} alí."
    }
    starting_for_another(line) {
        "The terminal is starting for another command. Run {line} there once that one ends.",
        "O terminal estase a iniciar para outra orde. Executa {line} alí cando esa remate."
    }
    input_full {
        "The terminal is catching up. Wait before pasting more text.",
        "O terminal aínda está a poñerse ao día. Agarda antes de pegar máis texto."
    }
    input_too_large {
        "This text is larger than the 4 MiB a terminal takes at once. Paste it in parts, or put it in a file.",
        "Este texto supera os 4 MiB que un terminal admite dunha vez. Pégao por partes ou pono nun ficheiro."
    }
    session_failed {
        "The terminal stopped working. Start a new shell.",
        "O terminal deixou de funcionar. Inicia un shell novo."
    }
    input_failed {
        "Input could not be sent. The session may have ended or still be catching up.",
        "Non se puido enviar o texto. Pode que a sesión rematase ou que aínda se estea a poñer ao día."
    }
    resize_failed {
        "The terminal could not take the new size of its pane.",
        "O terminal non puido adoptar o novo tamaño do seu panel."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:23.590975
+ Revised: 	2026/12/27 04:09:23.590975
*/

//! The update banner and its buttons, which Settings › Updates shares.

orin_i18n::texts! {
    available(version) { "Orin {version} is available.", "Orin {version} está dispoñible." }
    /// Installed, with the restart asked for.
    installed_starts_on_close(version) {
        "Orin {version} is installed. It starts when you close Orin.",
        "Orin {version} está instalado. Iniciarase cando peches Orin."
    }
    installed_starts_next_time(version) {
        "Orin {version} is installed. It starts the next time you open Orin.",
        "Orin {version} está instalado. Iniciarase a próxima vez que abras Orin."
    }
    downloading_percent(version, percent) {
        "Downloading Orin {version}… {percent} %",
        "Descargando Orin {version}… {percent} %"
    }
    /// While the size isn't known.
    downloading_size(version, size) {
        "Downloading Orin {version}… {size} MiB",
        "Descargando Orin {version}… {size} MiB"
    }
    restart_now { "Restart now", "Reiniciar agora" }
    skip { "Skip this version", "Saltar esta versión" }
    hide { "Hide until Orin starts again", "Agochar ata que Orin se inicie de novo" }
    stop_download {
        "Stop the download; nothing is installed",
        "Parar a descarga; non se instala nada"
    }
    update { "Update and restart", "Actualizar e reiniciar" }
    update_help {
        "Download, verify, and restart into the new version",
        "Descargar, verificar e reiniciar coa versión nova"
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

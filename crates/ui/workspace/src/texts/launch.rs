/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:30.524410
+ Revised: 	2026/12/27 04:09:30.524410
*/

//! What stops Orin from starting, or from starting whole.

orin_i18n::texts! {
    no_config_folder {
        "Orin could not locate your configuration folder. Use --settings FILE.",
        "Orin non atopou o teu cartafol de configuración. Usa --settings FICHEIRO."
    }
    no_window {
        "Orin could not open its window. Check your graphics driver and display session.",
        "Orin non puido abrir a súa xanela. Comproba o controlador gráfico e a sesión de pantalla."
    }
    no_workers {
        "Orin could not start its background workers. Close it and try again.",
        "Orin non puido iniciar os seus procesos en segundo plano. Péchao e téntao de novo."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:19.405666
+ Revised: 	2026/12/27 04:09:19.405666
*/

//! The sync row: the switch, where the sync is, and the notice after the first one.

orin_i18n::texts! {
    sync { "Sync preferences", "Sincronizar as preferencias" }
    sync_help {
        "Your theme, text size, layout, agent options and settings, update checks and changed shortcuts follow your account to every computer. Projects, paths, fonts and window places stay here.",
        "O tema, o tamaño do texto, a disposición, as opcións e os axustes dos axentes, a busca de actualizacións e os atallos cambiados acompañan a túa conta en cada ordenador. Os proxectos, as rutas, os tipos de letra e as posicións das xanelas quedan aquí."
    }
    off { "Sync is off on this computer.", "A sincronización está desactivada neste ordenador." }
    not_yet { "Not synced yet.", "Aínda sen sincronizar." }
    syncing { "Syncing…", "Sincronizando…" }
    offline { "Waiting for a connection.", "Agardando pola conexión." }
    paused {
        "Update Orin to sync: your account's preferences come from a newer version.",
        "Actualiza Orin para sincronizar: as preferencias da túa conta son dunha versión máis nova."
    }
    just_now { "Synced just now.", "Sincronizado agora mesmo." }
    minutes_ago(minutes) { "Synced {minutes} min ago.", "Sincronizado hai {minutes} min." }
    hours_ago(hours) { "Synced {hours} h ago.", "Sincronizado hai {hours} h." }
    applied {
        "Your account's preferences were applied.",
        "Aplicáronse as preferencias da túa conta."
    }
    keep_this_computers { "Keep this computer's instead", "Manter as deste ordenador" }
    dismiss { "Dismiss", "Agochar" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

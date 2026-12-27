/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:40:22.969504
+ Revised: 	2026/12/27 03:40:22.969504
*/

//! Why a file, a folder or a job failed, and what to do about it.

orin_i18n::texts! {
    external_change {
        "This file changed outside the editor. Your unsaved edits are preserved; reload to review the disk version before saving.",
        "Este ficheiro cambiou fóra do editor. Os teus cambios sen gardar consérvanse; recárgao para revisar a versión do disco antes de gardar."
    }
    too_large {
        "This file is larger than the 1 MiB viewing limit. Open a smaller file.",
        "Este ficheiro supera o límite de visualización de 1 MiB. Abre un máis pequeno."
    }
    binary {
        "This is a binary file. The code viewer shows text files.",
        "Este é un ficheiro binario. O visor de código amosa ficheiros de texto."
    }
    encoding {
        "This file is not UTF-8 text and cannot be displayed here.",
        "Este ficheiro non é texto UTF-8 e non se pode amosar aquí."
    }
    outside_project {
        "This path is outside the open project. Choose a file inside the project folder.",
        "Esta ruta está fóra do proxecto aberto. Escolle un ficheiro do cartafol do proxecto."
    }
    not_directory {
        "Choose a project folder rather than a file.",
        "Escolle un cartafol de proxecto, non un ficheiro."
    }
    git {
        "The Git diff could not be read. Check that this folder is a Git repository and Git is installed.",
        "Non se puideron ler as diferenzas de Git. Comproba que este cartafol é un repositorio de Git e que Git está instalado."
    }
    submodule {
        "This file belongs to a Git submodule, which keeps its own changes. Open the submodule's folder as a project to see them.",
        "Este ficheiro pertence a un submódulo de Git, que leva os seus propios cambios. Abre o cartafol do submódulo como proxecto para velos."
    }
    /// "Files" is the listing of that name.
    folder_not_file {
        "This is a folder, not a file. Open its files from Files.",
        "Isto é un cartafol, non un ficheiro. Abre os seus ficheiros desde Ficheiros."
    }
    changing {
        "This file was changing while Orin read it. Select it again once it settles.",
        "Este ficheiro estaba cambiando mentres Orin o lía. Selecciónao de novo cando deixe de cambiar."
    }
    unreadable {
        "This file or folder could not be read. Check that it still exists and is accessible, then refresh.",
        "Non se puido ler este ficheiro ou cartafol. Comproba que aínda existe e que tes acceso a el, e despois actualiza."
    }
    save_too_large {
        "The file was not saved: its text is larger than the 1 MiB limit. Shorten it and save again.",
        "O ficheiro non se gardou: o seu texto supera o límite de 1 MiB. Acúrtao e garda de novo."
    }
    save_outside_project {
        "The file was not saved: its path now leads outside the open project. Your edits are kept in the editor.",
        "O ficheiro non se gardou: a súa ruta leva agora fóra do proxecto aberto. Os teus cambios seguen no editor."
    }
    save_failed {
        "The file was not saved. Check that its folder still exists and that you may write to it, then save again. Your edits are kept in the editor.",
        "O ficheiro non se gardou. Comproba que o seu cartafol aínda existe e que podes escribir nel, e garda de novo. Os teus cambios seguen no editor."
    }
    /// In the folder's own place in the tree, as the two after it.
    folder { "This folder couldn't be read.", "Non se puido ler este cartafol." }
    folder_denied {
        "You don't have permission to read this folder.",
        "Non tes permiso para ler este cartafol."
    }
    folder_outside {
        "This folder leads outside the project.",
        "Este cartafol leva fóra do proxecto."
    }
    /// "Refresh" is the button of that name, here and in the next one.
    watch_failed {
        "Automatic refresh could not read a folder change. Use Refresh to try again.",
        "A actualización automática non puido ler un cambio nun cartafol. Usa Actualizar para tentalo de novo."
    }
    watcher_unavailable {
        "Automatic file refresh is unavailable. Use Refresh to see changes.",
        "A actualización automática dos ficheiros non está dispoñible. Usa Actualizar para ver os cambios."
    }
    /// A job refused as Orin quits.
    closing { "The workspace is closing.", "O espazo de traballo estase a pechar." }
    /// A job refused for the many before it.
    busy {
        "The workspace is busy. Try again in a moment.",
        "O espazo de traballo está ocupado. Téntao de novo nun momento."
    }
    no_workers {
        "Orin's background workers aren't running. Close Orin and start it again.",
        "Os procesos en segundo plano de Orin non están en marcha. Pecha Orin e ábreo de novo."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

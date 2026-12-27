/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:09:21.832545
+ Revised: 	2026/12/27 04:22:18.510203
*/

//! Settings › Layout.

orin_i18n::texts! {
    layout { "Layout", "Disposición" }
    layout_help {
        "How the window is arranged. Each layout keeps its own sizes, order and options.",
        "Como se organiza a xanela. Cada disposición garda os seus tamaños, orde e opcións."
    }
    agents_as { "Agents appear as", "Os axentes aparecen como" }
    agents_as_help {
        "A column shows one tab per agent with its conversation; tabs in the editor open each conversation as an editor tab instead. Closing a conversation tab doesn't stop the agent.",
        "Unha columna amosa unha lapela por axente coa súa conversa; coas lapelas no editor, cada conversa ábrese como unha lapela do editor. Pechar a lapela dunha conversa non detén o axente."
    }
    agents_column { "A column", "Unha columna" }
    agents_tabs { "Tabs in the editor", "Lapelas no editor" }
    terminal_docks { "Terminal docks", "Posición do terminal" }
    /// Its key follows in brackets, so it has no full stop.
    terminal_docks_help {
        "At the bottom it is a drawer under the other regions; as a column it sits beside them and moves like the other regions. Its key opens and closes it",
        "Abaixo é un caixón debaixo das outras zonas; como columna está a carón delas e móvese como as demais. A súa tecla ábreo e péchao"
    }
    dock_bottom { "At the bottom", "Abaixo" }
    dock_column { "As a column", "Como columna" }
    /// Also the button's label and tooltip.
    reset { "Reset the layout", "Restablecer a disposición" }
    reset_help {
        "Drag a region's header to move it, drag a divider to resize, and use the title bar's buttons to hide regions. Reset puts this layout's regions back in order at their default widths and options, with the terminal closed at its first height, which every layout shares; other layouts keep their regions.",
        "Arrastra a cabeceira dunha zona para movela, arrastra un separador para cambiar o tamaño e usa os botóns da barra de título para agochar zonas. Restablecer devolve as zonas desta disposición á súa orde, anchos e opcións predeterminados, co terminal pechado e na súa altura inicial, que comparten todas as disposicións; as outras conservan as súas zonas."
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn unit_every_text_matches_in_every_language() {
        orin_i18n::check::texts(super::ALL);
    }
}

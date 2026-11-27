// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:19:27.695141
//+ Revised: 	2026/11/25 19:51:08.939296
// -----------------------------------------------------------------------------

//! How a span's style is drawn, and how many cells fit a pane.

use super::*;

fn span(text: &str) -> ScreenSpan {
    ScreenSpan {
        text: text.into(),
        columns: text.chars().count().try_into().unwrap(),
        single: true,
        ..ScreenSpan::default()
    }
}

pub(super) fn grid() -> Grid {
    Grid {
        font: font("Test"),
        text: px(13.),
        cell: px(7.),
        line: px(18.),
    }
}

#[test]
fn regression_an_inverse_span_swaps_its_colours() {
    // Selections and status bars of full-screen programs were drawn as plain text.
    let red = [255, 0, 0];
    let plain = ScreenSpan {
        foreground: Some(red),
        ..span("text")
    };
    assert_eq!(span_colors(&plain), (color(red), None));
    let inverse = ScreenSpan {
        inverse: true,
        ..plain
    };
    let screen = rgb(theme::colors().background);
    assert_eq!(span_colors(&inverse), (screen, Some(color(red))));
    let blue = [0, 0, 255];
    let both = ScreenSpan {
        background: Some(blue),
        ..inverse
    };
    assert_eq!(span_colors(&both), (color(blue), Some(color(red))));
}

#[test]
fn regression_underlines_and_italics_reach_the_text() {
    let run = grid().run(&ScreenSpan {
        italic: true,
        underline: true,
        ..span("text")
    });
    assert_eq!(run.font.style, FontStyle::Italic);
    assert!(run.underline.is_some());
    let plain = grid().run(&span("text"));
    assert_eq!(plain.font.style, FontStyle::Normal);
    assert!(plain.underline.is_none());
}

#[test]
fn unit_only_single_column_characters_are_placed_by_the_cell() {
    assert_eq!(grid().glyph_width(&span("ab")), Some(px(7.)));
    let wide = ScreenSpan {
        columns: 2,
        single: false,
        ..span("\u{667a}")
    };
    assert_eq!(grid().glyph_width(&wide), None);
}

#[test]
fn unit_a_pane_holds_the_cells_of_the_font_it_is_drawn_in() {
    assert_eq!(cells(px(70.), px(7.), COLUMNS), 10);
    assert_eq!(cells(px(69.), px(7.), COLUMNS), 9);
    assert_eq!(cells(px(0.), px(7.), COLUMNS), 2);
    let bounds = Bounds::new(point(px(5.), px(6.)), size(px(100.), px(100.)));
    assert_eq!(
        grid().cell_origin(bounds, 2, 3),
        point(px(5. + 21.), px(6. + 36.))
    );
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:47.813262
//+ Revised: 	2026/11/24 11:25:47.813262
// -----------------------------------------------------------------------------

//! Where a link is drawn, which is where its ring goes: on one row, over several, and from the
//! start of one.

use crate::markdown_view::links::{Link, LinkedText};
use gpui::{
    Bounds, Context, IntoElement, Pixels, Render, StyledText, TestAppContext, Window, div,
    prelude::*, px,
};

/// A text in a narrow box, drawn, for [`LinkedText`].
struct Narrow {
    text: &'static str,
    drawn: Option<LinkedText>,
}

impl Render for Narrow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let text = StyledText::new(self.text);
        self.drawn = Some(LinkedText {
            text: self.text.into(),
            layout: text.layout().clone(),
        });
        div().w(px(100.)).child(text)
    }
}

/// The boxes of `link`, a part of `text`, in the narrow box.
fn rows_of(text: &'static str, link: &str, cx: &mut TestAppContext) -> Vec<Bounds<Pixels>> {
    let start = text.find(link).expect("the link");
    let link = Link {
        range: start..start + link.len(),
        destination: String::new(),
    };
    let (view, cx) = cx.add_window_view(|_, _| Narrow { text, drawn: None });
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        let drawn = view.drawn.as_ref().expect("drawn");
        let rows = drawn.rows(&link.range);
        let around = drawn.around(&link.range).expect("a place");
        assert_eq!(around.top(), rows.first().expect("a row").top());
        assert_eq!(around.bottom(), rows.last().expect("a row").bottom());
        rows
    })
}

#[gpui::test]
fn component_a_link_on_one_row_has_one_ring(cx: &mut TestAppContext) {
    assert_eq!(rows_of("ab cd ef", "cd", cx).len(), 1);
}

#[gpui::test]
fn component_a_wrapped_link_has_a_ring_per_row(cx: &mut TestAppContext) {
    let text = "a wörd and a link that goes on over several rows of the box";
    let rows = rows_of(text, "link that goes on over several", cx);
    assert!(rows.len() > 1, "{rows:?}");
    for (above, below) in rows.iter().zip(&rows[1..]) {
        assert!(below.top() >= above.bottom(), "{rows:?}");
        assert_eq!(below.left(), px(0.), "from the start of its row");
    }
}

#[gpui::test]
fn component_a_link_from_the_start_of_a_row_is_ringed_there(cx: &mut TestAppContext) {
    // The position of its first character is the end of the row above.
    for link in ["bbbbbbbb", "cccccccc"] {
        let rows = rows_of("aaaaaaaa bbbbbbbb cccccccc", link, cx);
        assert_eq!(rows.len(), 1, "{link}: {rows:?}");
        assert!(rows[0].top() > px(0.), "{link}: {rows:?}");
        assert_eq!(rows[0].left(), px(0.), "{link}: {rows:?}");
    }
}

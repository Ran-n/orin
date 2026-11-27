// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 01:36:44.534931
//+ Revised: 	2026/11/25 19:51:09.674069
// -----------------------------------------------------------------------------

//! An empty GPUI window and nothing else: the idle-cost baseline Orin is measured against
//! (the resource budgets,
//! `docs/design-decisions.md`, row 8). `--test-driver` cloaks it as Orin's test runs are, so
//! input at the machine can't reach it while it is measured.

use gpui::{App, AppContext, Application, Context, Window, WindowOptions, div, prelude::*};
use orin_ui_workspace::test_window::{self, Runner};

struct Empty;

impl Render for Empty {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().bg(gpui::rgb(0x282828))
    }
}

fn main() {
    let cloaked = std::env::args().any(|arg| arg == "--test-driver");
    test_window::hide_if_asked(Runner::from(cloaked));
    Application::new().run(move |cx: &mut App| {
        let options = WindowOptions {
            focus: !cloaked,
            ..Default::default()
        };
        if let Err(error) = cx.open_window(options, |_, cx| cx.new(|_| Empty)) {
            eprintln!("The window could not open: {error}");
            cx.quit();
        }
    });
}

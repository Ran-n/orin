// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:55:04.633531
//+ Revised: 	2026/11/18 17:55:04.633531
// -----------------------------------------------------------------------------

//! Paging through a terminal's history: as far as the oldest kept line, back to the live screen,
//! in screens of any height.

use orin_terminal::TerminalScreen;

/// Prints `count` numbered lines (`line-001` …) into `screen`.
fn print_lines(screen: &mut TerminalScreen, count: usize) {
    let output: String = (1..=count)
        .map(|line| format!("line-{line:03}\r\n"))
        .collect();
    screen.process(output.as_bytes());
}

/// The text of the screen's top row, without trailing blanks.
fn top_row(screen: &TerminalScreen) -> String {
    let row = &screen.snapshot().rows[0];
    row.spans
        .iter()
        .map(|span| span.text.as_str())
        .collect::<String>()
        .trim_end()
        .to_owned()
}

/// Pages back 12 lines at a time, as PageUp does, `pages` times.
fn page_up(screen: &mut TerminalScreen, pages: usize) {
    for _ in 0..pages {
        screen.scroll(12);
    }
}

#[test]
fn unit_paging_back_through_a_short_screen_stops_at_the_oldest_line() {
    let mut screen = TerminalScreen::new(5, 20).unwrap();
    print_lines(&mut screen, 200);

    page_up(&mut screen, 30);

    assert_eq!(
        top_row(&screen),
        "line-001",
        "the oldest kept line is on top"
    );
    let history = screen.snapshot().scrollback;
    page_up(&mut screen, 1);
    assert_eq!(
        screen.snapshot().scrollback,
        history,
        "PageUp past the oldest line does nothing"
    );
}

#[test]
fn unit_paging_forward_returns_to_the_live_screen() {
    let mut screen = TerminalScreen::new(5, 20).unwrap();
    print_lines(&mut screen, 200);
    let live = screen.snapshot().text;
    page_up(&mut screen, 30);

    for _ in 0..30 {
        screen.scroll(-12);
    }

    assert_eq!(screen.snapshot().scrollback, 0);
    assert_eq!(
        screen.snapshot().text,
        live,
        "the live screen is shown again"
    );
}

#[test]
fn unit_paging_back_in_a_one_row_screen_reaches_the_oldest_line() {
    let mut screen = TerminalScreen::new(1, 20).unwrap();
    print_lines(&mut screen, 200);

    page_up(&mut screen, 30);

    assert_eq!(top_row(&screen), "line-001");
}

#[test]
fn unit_scrolling_with_no_history_does_nothing() {
    let mut screen = TerminalScreen::new(5, 20).unwrap();
    screen.process(b"only line");

    page_up(&mut screen, 3);

    assert_eq!(screen.snapshot().scrollback, 0);
    assert_eq!(screen.snapshot().text, "only line");
}

#[test]
fn regression_scroll_offset_past_the_row_count_does_not_overflow() {
    // vt100 0.15.2 panicked in a debug build (grid.rs:125) once the offset passed the screen's row count.
    let mut screen = TerminalScreen::new(5, 20).unwrap();
    print_lines(&mut screen, 40);

    screen.scroll(12);

    assert_eq!(screen.snapshot().scrollback, 12);
    assert_eq!(
        top_row(&screen),
        "line-025",
        "12 lines above the live screen's top"
    );
}

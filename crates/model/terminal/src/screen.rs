// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:13:51.932350
//+ Revised: 	2026/11/25 19:50:55.921426
// -----------------------------------------------------------------------------

//! The screen a shell draws on: the VT parser, and the snapshot of it the window reads.
//!
//! Doesn't own: reading the shell's output (`reader.rs`) or drawing it (`orin-ui-terminal`).

use super::{
    cells::screen_row,
    keyboard::{CursorKeys, PasteMode},
};
use split_character::SplitCharacter;
use std::num::NonZeroU16;
use std::sync::{Arc, Mutex, MutexGuard};

/// How many lines that scrolled off the top are kept.
const SCROLLBACK_LINES: usize = 1_000;

/// One contiguous terminal style run; spaces retain their backgrounds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the style attributes combine freely, and `single` is about the text, not its style"
)]
pub struct ScreenSpan {
    pub text: String,
    /// Where the span starts in its row, and how many columns it covers.
    pub column: u16,
    pub columns: u16,
    pub foreground: Option<[u8; 3]>,
    pub background: Option<[u8; 3]>,
    pub bold: bool,
    pub underline: bool,
    pub italic: bool,
    pub inverse: bool,
    /// Whether every cell of the span holds one character in one column.
    pub single: bool,
}

impl ScreenSpan {
    /// Whether each character fills exactly one column, unlike a wide or combined one. Not read
    /// from the text: a wide character of two code points has as many characters as columns.
    pub fn is_one_character_per_column(&self) -> bool {
        self.single
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScreenRow {
    pub spans: Vec<ScreenSpan>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TerminalSnapshot {
    pub rows: Vec<ScreenRow>,
    pub cursor: (u16, u16),
    pub cursor_visible: bool,
    pub cursor_keys: CursorKeys,
    pub paste: PasteMode,
    pub scrollback: usize,
    pub running: bool,
    pub exit_code: Option<u32>,
    pub text: String,
    pub error: Option<String>,
}

/// Bounded VT state shared by the PTY reader and its UI snapshot cache.
pub struct TerminalScreen {
    parser: vt100::Parser,
    /// Holds a character cut off at the end of a read, which the parser mishandles.
    split: SplitCharacter,
    snapshot: TerminalSnapshot,
    /// Goes up whenever the snapshot changes, so a reader can tell it changed without copying it.
    generation: u64,
}

pub(super) type SharedScreen = Arc<Mutex<TerminalScreen>>;

impl TerminalScreen {
    pub fn new(rows: u16, cols: u16) -> anyhow::Result<Self> {
        let (rows, cols) = validate_size(rows, cols)?;
        let mut screen = Self {
            parser: vt100::Parser::new(rows, cols, SCROLLBACK_LINES),
            split: SplitCharacter::default(),
            snapshot: TerminalSnapshot::default(),
            generation: 0,
        };
        screen.refresh();
        Ok(screen)
    }

    pub fn process(&mut self, bytes: &[u8]) {
        self.feed(bytes);
        self.refresh();
    }

    /// Parse `bytes` without rebuilding the snapshot; call [`Self::process`] (or
    /// `process(&[])`) once a whole read is in.
    pub(super) fn feed(&mut self, bytes: &[u8]) {
        let whole = self.split.complete(bytes);
        self.parser.process(&whole);
    }

    /// Where the cursor is right now (row, column; zero-based), without a snapshot.
    pub(super) fn cursor(&self) -> (u16, u16) {
        let screen = self.parser.screen();
        let (row, column) = screen.cursor_position();
        // After a full line the parser counts one column past the grid until the wrap happens.
        (row, column.min(screen.size().1.get() - 1))
    }

    pub fn resize(&mut self, rows: u16, cols: u16) -> anyhow::Result<()> {
        let (rows, cols) = validate_size(rows, cols)?;
        self.parser.set_size(rows, cols);
        self.refresh();
        Ok(())
    }

    pub fn snapshot(&self) -> TerminalSnapshot {
        self.snapshot.clone()
    }

    /// How many times the snapshot has changed; equal numbers mean an equal snapshot.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Move the view `lines` further back into history (negative: towards the live screen), stopping at the
    /// oldest kept line and at the live screen.
    pub fn scroll(&mut self, lines: i32) {
        let screen = self.parser.screen();
        let offset = scroll_offset(screen.scrollback(), lines, screen.scrollback_len());
        self.parser.screen_mut().set_scrollback(offset);
        self.refresh();
    }

    pub(super) fn mark_running(&mut self) {
        self.snapshot.running = true;
        self.changed();
    }

    pub(super) fn mark_exited(&mut self, code: u32) {
        self.snapshot.running = false;
        self.snapshot.exit_code = Some(code);
        self.changed();
    }

    /// The shell is gone, though nobody learned how it ended.
    pub(super) fn mark_stopped(&mut self) {
        self.snapshot.running = false;
        self.changed();
    }

    pub(super) fn set_error(&mut self, error: String) {
        self.snapshot.error = Some(error);
        self.changed();
    }

    /// The snapshot changed: count it, and wake the window to show it.
    fn changed(&mut self) {
        self.generation += 1;
        orin_process::wake::signal();
    }

    fn refresh(&mut self) {
        self.changed();
        self.snapshot.cursor = self.cursor();
        let screen = self.parser.screen();
        let (rows, cols) = screen.size();
        let (rows, cols) = (rows.get(), cols.get());
        self.snapshot.rows = (0..rows).map(|row| screen_row(screen, row, cols)).collect();
        self.snapshot.cursor_visible = !screen.hide_cursor();
        self.snapshot.cursor_keys = if screen.application_cursor() {
            CursorKeys::Application
        } else {
            CursorKeys::Normal
        };
        self.snapshot.paste = if screen.bracketed_paste() {
            PasteMode::Bracketed
        } else {
            PasteMode::Plain
        };
        self.snapshot.scrollback = screen.scrollback();
        self.snapshot.text = screen.contents();
    }
}

const MAX_ROWS: u16 = 512;
const MAX_COLUMNS: u16 = 1_024;
const MAX_CELLS: u32 = 131_072;

/// The new scrollback offset after scrolling `lines` from `offset`, kept within the `history` lines held.
/// Clamped here rather than left to the parser, so a parser's own bounds checks never decide what is drawn.
fn scroll_offset(offset: usize, lines: i32, history: usize) -> usize {
    offset.saturating_add_signed(lines as isize).min(history)
}

/// Checks a terminal size and returns it in the parser's non-zero form.
pub(super) fn validate_size(rows: u16, cols: u16) -> anyhow::Result<(NonZeroU16, NonZeroU16)> {
    anyhow::ensure!(
        rows > 0
            && cols > 0
            && rows <= MAX_ROWS
            && cols <= MAX_COLUMNS
            && u32::from(rows) * u32::from(cols) <= MAX_CELLS,
        "Terminal dimensions must be positive and contain at most {MAX_CELLS} cells ({MAX_ROWS} rows, {MAX_COLUMNS} columns)."
    );
    let non_zero =
        |value| NonZeroU16::new(value).ok_or_else(|| anyhow::anyhow!("terminal size is zero"));
    Ok((non_zero(rows)?, non_zero(cols)?))
}

pub(super) fn lock(screen: &SharedScreen) -> MutexGuard<'_, TerminalScreen> {
    screen.lock().unwrap_or_else(|poisoned| {
        tracing::error!("terminal screen lock was poisoned");
        let mut state = poisoned.into_inner();
        state.set_error("Terminal screen state was interrupted.".into());
        state
    })
}

mod split_character;
#[cfg(test)]
mod tests;

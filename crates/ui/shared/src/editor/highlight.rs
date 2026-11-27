// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 02:14:24.387423
//+ Revised: 	2026/11/26 10:09:44.721601
// -----------------------------------------------------------------------------

//! A file's colours, worked out on the highlight thread. The editor draws what is ready: the
//! colours of the text as it was, clipped to each line, until the new ones come back.

use super::motion::lines;
use crate::highlight;
use orin_syntax::{Highlighter, Token};
use std::{
    ops::Range,
    path::Path,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
};

/// One line's token spans, in byte offsets.
pub type LineTokens = Vec<(Range<usize>, Token)>;

/// Which text the colours belong to: the buffer's revision, and the last line coloured.
type Key = (u64, usize);

/// Colours finished on the highlight thread, waiting for the next frame.
type Finished = Arc<Mutex<Option<(Key, Vec<LineTokens>)>>>;

pub struct Highlight {
    language: String,
    highlighter: Arc<Mutex<Highlighter>>,
    /// The colours drawn now, and the text they belong to.
    tokens: Vec<LineTokens>,
    drawn: Option<Key>,
    /// The text last sent to the highlight thread.
    asked: Option<Key>,
    finished: Finished,
    busy: Arc<AtomicBool>,
}

impl Highlight {
    /// Colours for the file at `path`, if a grammar knows its language.
    pub fn for_path(path: &Path) -> Option<Self> {
        let highlighter = Highlighter::for_path(path)?;
        Some(Self {
            language: highlighter.language().to_owned(),
            highlighter: Arc::new(Mutex::new(highlighter)),
            tokens: Vec::new(),
            drawn: None,
            asked: None,
            finished: Arc::default(),
            busy: Arc::default(),
        })
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    /// The colours to draw for revision `revision` down to line `last`: the newest ready. When
    /// they are for other text, the highlight thread is asked for these (`text` is called then
    /// only, so an unchanged file is never copied).
    pub fn tokens(
        &mut self,
        revision: u64,
        last: usize,
        text: impl FnOnce() -> Arc<str>,
    ) -> &[LineTokens] {
        if let Some((key, tokens)) = lock(&self.finished).take() {
            self.tokens = tokens;
            self.drawn = Some(key);
        }
        let wanted = Some((revision, last));
        if self.drawn != wanted && self.asked != wanted && !self.busy.load(Ordering::Acquire) {
            self.ask((revision, last), text());
        }
        &self.tokens
    }

    fn ask(&mut self, key: Key, text: Arc<str>) {
        self.busy.store(true, Ordering::Release);
        self.asked = Some(key);
        let (highlighter, finished) = (self.highlighter.clone(), self.finished.clone());
        let idle = IdleOnDrop(self.busy.clone());
        // A job that can't start is dropped, which makes this idle again.
        highlight::run(move || {
            let tokens = colour(&mut lock(&highlighter), &text, key.1);
            *lock(&finished) = Some((key, tokens));
            drop(idle);
            highlight::finished();
        });
    }
}

/// Marks the job over however it ends: a grammar that panics must not leave the file waiting for
/// colours that never come.
struct IdleOnDrop(Arc<AtomicBool>);

impl Drop for IdleOnDrop {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// The token spans of `text`'s lines down to `last`.
fn colour(highlighter: &mut Highlighter, text: &str, last: usize) -> Vec<LineTokens> {
    let lines: Vec<&str> = lines(text).map(|(_, line)| line).collect();
    highlighter
        .highlight(&lines, last)
        .into_iter()
        .map(<[_]>::to_vec)
        .collect()
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regression_a_grammar_that_panics_leaves_the_file_ready_for_the_next_colours() {
        // The file stayed busy for ever, and drew plain until it was opened again.
        let busy = Arc::new(AtomicBool::new(true));
        let idle = IdleOnDrop(busy.clone());
        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            let _idle = idle;
            panic!("failure under test");
        }));
        assert!(panicked.is_err());
        assert!(!busy.load(Ordering::Acquire));
    }
}

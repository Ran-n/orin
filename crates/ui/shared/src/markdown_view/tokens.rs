// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:10:41.413260
//+ Revised: 	2026/11/24 07:50:19.275046
// -----------------------------------------------------------------------------

//! The tokens of the code blocks on screen, kept between frames. A view repaints for each blink,
//! scroll and streamed word, and a conversation can hold many blocks, so each is coloured once, on
//! the highlight thread; it draws plain until then. A block still being streamed keeps the colours
//! it has and is coloured on from them, one job at a time, so it never blinks plain between words
//! and a long one costs no more per word than a short one.

use crate::highlight;
use orin_syntax::{Highlighter, Token};
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    ops::Range,
    sync::{Arc, LazyLock, Mutex, MutexGuard},
};

/// One line's tokens.
type LineTokens = Vec<(Range<usize>, Token)>;

/// One code block's tokens, line by line.
pub(super) type CodeTokens = Arc<[LineTokens]>;

/// How many code blocks keep their tokens between frames.
pub(super) const TOKEN_CACHE_BLOCKS: usize = 256;
/// How much code text those blocks may hold together; a few huge blocks count as many.
pub(super) const TOKEN_CACHE_BYTES: usize = 8 * 1024 * 1024;

/// Whether a block's tokens are its own, or still those of a shorter text it grew from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Work {
    UnderWay,
    Done,
}

struct Block {
    language: String,
    code: Arc<str>,
    tokens: CodeTokens,
    work: Work,
    /// Keeps the lines already parsed, so a text that grew is parsed on from where it ended.
    highlighter: Arc<Mutex<Highlighter>>,
    /// When the block was last drawn, in draws of any block.
    used: u64,
}

/// A block's colours to work out.
struct Job {
    key: u64,
    code: Arc<str>,
    highlighter: Arc<Mutex<Highlighter>>,
}

#[derive(Default)]
struct Cache {
    blocks: HashMap<u64, Block>,
    draws: u64,
}

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Mutex::default);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

/// The tokens of `code` in `language` so far: none for a language no grammar knows or a block new
/// on screen, whose work this call starts, and otherwise the newest worked out.
pub(super) fn code_tokens(language: Option<&str>, code: &str) -> CodeTokens {
    let Some(language) = language else {
        return CodeTokens::default();
    };
    let mut hasher = DefaultHasher::new();
    (language, code).hash(&mut hasher);
    let key = hasher.finish();
    let (tokens, job) = lock(&CACHE).draw(key, language, code);
    if let Some(job) = job {
        colour_later(job);
    }
    tokens
}

impl Cache {
    /// The tokens to draw the block with, and the work to start for it, if any.
    fn draw(&mut self, key: u64, language: &str, code: &str) -> (CodeTokens, Option<Job>) {
        self.draws += 1;
        if let Some(block) = self.blocks.get_mut(&key) {
            block.used = self.draws;
            return (block.tokens.clone(), None);
        }
        let grown = self.grown_from(language, code);
        if let Some(shorter) = grown.and_then(|grown| self.blocks.get_mut(&grown))
            && shorter.work == Work::UnderWay
        {
            // One job at a time: the frame that shows its answer asks for the rest.
            shorter.used = self.draws;
            return (shorter.tokens.clone(), None);
        }
        let shorter = grown.and_then(|grown| self.blocks.remove(&grown));
        self.start(key, (language, code), shorter)
    }

    /// The block of which `code` is a longer text, as a streamed block grows; the longest one.
    fn grown_from(&self, language: &str, code: &str) -> Option<u64> {
        let shorter = |block: &Block| {
            block.language == language && !block.code.is_empty() && code.starts_with(&*block.code)
        };
        let blocks = self.blocks.iter().filter(|(_, block)| shorter(block));
        blocks
            .max_by_key(|(_, block)| block.code.len())
            .map(|(key, _)| *key)
    }

    /// Keep a new block, carrying on from `shorter`, and return the work it needs.
    fn start(
        &mut self,
        key: u64,
        (language, code): (&str, &str),
        shorter: Option<Block>,
    ) -> (CodeTokens, Option<Job>) {
        let (tokens, highlighter) = match shorter {
            Some(block) => (block.tokens, block.highlighter),
            None => match Highlighter::for_language(language) {
                Some(highlighter) => (CodeTokens::default(), Arc::new(Mutex::new(highlighter))),
                None => return (CodeTokens::default(), None),
            },
        };
        self.make_room(code.len());
        let block = Block {
            language: language.to_owned(),
            code: Arc::from(code),
            tokens,
            work: Work::UnderWay,
            highlighter,
            used: self.draws,
        };
        let job = Job {
            key,
            code: block.code.clone(),
            highlighter: block.highlighter.clone(),
        };
        let tokens = block.tokens.clone();
        self.blocks.insert(key, block);
        (tokens, Some(job))
    }

    /// Forget the blocks drawn longest ago until a block of `incoming` bytes fits. A forgotten
    /// block is worked out again if it comes back; forgetting all of them would blink every block.
    fn make_room(&mut self, incoming: usize) {
        while self.blocks.len() >= TOKEN_CACHE_BLOCKS
            || self.code_bytes() + incoming > TOKEN_CACHE_BYTES
        {
            let oldest = self.blocks.iter().min_by_key(|(_, block)| block.used);
            let Some(key) = oldest.map(|(key, _)| *key) else {
                return;
            };
            self.blocks.remove(&key);
        }
    }

    /// The code text the cached blocks hold.
    fn code_bytes(&self) -> usize {
        self.blocks.values().map(|block| block.code.len()).sum()
    }

    /// The block's work is over, with its `tokens` or (a grammar failed) the ones it has.
    fn finish(&mut self, key: u64, tokens: Option<CodeTokens>) {
        if let Some(block) = self.blocks.get_mut(&key) {
            block.work = Work::Done;
            block.tokens = tokens.unwrap_or_else(|| block.tokens.clone());
        }
    }
}

/// Ends a block's work if nothing else did: a grammar that panicked, or a thread that isn't
/// running. The block keeps the colours it has and isn't asked for again on every frame.
struct Unfinished(u64);

impl Drop for Unfinished {
    fn drop(&mut self) {
        let mut cache = lock(&CACHE);
        if cache
            .blocks
            .get(&self.0)
            .is_some_and(|block| block.work == Work::UnderWay)
        {
            cache.finish(self.0, None);
        }
    }
}

/// Work out the block's tokens on the highlight thread and keep them.
fn colour_later(job: Job) {
    let unfinished = Unfinished(job.key);
    highlight::run(move || {
        // Held to the end: dropped by a panic too, or at once when the thread isn't running.
        let _unfinished = unfinished;
        let lines: Vec<&str> = job.code.split('\n').collect();
        let tokens = lock(&job.highlighter)
            .highlight(&lines, usize::MAX)
            .into_iter()
            .map(<[_]>::to_vec)
            .collect();
        lock(&CACHE).finish(job.key, Some(tokens));
        highlight::finished();
    });
}

#[cfg(test)]
mod tests;

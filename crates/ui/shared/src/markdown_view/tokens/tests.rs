// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:22:59.318891
//+ Revised: 	2026/11/24 07:50:20.502203
// -----------------------------------------------------------------------------

//! The token cache: a streamed block keeps its colours, one job at a time, and a full cache forgets
//! one block.

use super::*;

const LANGUAGE: &str = "rust";

fn drawn(cache: &mut Cache, key: u64, code: &str) -> (CodeTokens, Option<Job>) {
    cache.draw(key, LANGUAGE, code)
}

fn coloured(job: &Job) -> CodeTokens {
    let lines: Vec<&str> = job.code.split('\n').collect();
    let mut highlighter = lock(&job.highlighter);
    let tokens = highlighter.highlight(&lines, usize::MAX);
    tokens.into_iter().map(<[_]>::to_vec).collect()
}

#[test]
fn regression_a_streamed_block_keeps_its_colours_and_one_job() {
    // Every streamed word was a new block: plain again, and parsed again from the start.
    let mut cache = Cache::default();
    let (plain, job) = drawn(&mut cache, 1, "let a");
    assert!(plain.is_empty());
    let job = job.expect("a new block is worked out");
    let (_, second) = drawn(&mut cache, 2, "let a = 1;");
    assert!(second.is_none(), "the first job is still under way");
    let first = coloured(&job);
    cache.finish(job.key, Some(first.clone()));
    let (shown, next) = drawn(&mut cache, 3, "let a = 1;\nlet b");
    assert_eq!(shown, first, "the colours it has stay until the new ones");
    let next = next.expect("then the newest text is worked out");
    assert!(
        Arc::ptr_eq(&next.highlighter, &job.highlighter),
        "from there on"
    );
    assert_eq!(cache.blocks.len(), 1, "it is one block");
    let tokens = coloured(&next);
    cache.finish(next.key, Some(tokens.clone()));
    assert_eq!(drawn(&mut cache, 3, "let a = 1;\nlet b").0, tokens);
}

#[test]
fn unit_blocks_that_start_alike_settle_side_by_side() {
    let mut cache = Cache::default();
    for _ in 0..4 {
        for (key, code) in [(1, "let a;"), (2, "let a;\nlet b;")] {
            if let Some(job) = drawn(&mut cache, key, code).1 {
                let tokens = coloured(&job);
                cache.finish(job.key, Some(tokens));
            }
        }
    }
    assert_eq!(drawn(&mut cache, 1, "let a;").0.len(), 1);
    assert_eq!(drawn(&mut cache, 2, "let a;\nlet b;").0.len(), 2);
    assert!(
        drawn(&mut cache, 1, "let a;").1.is_none(),
        "nothing is asked again"
    );
}

#[test]
fn regression_a_full_cache_forgets_only_the_block_drawn_longest_ago() {
    // It forgot every block, so every block on screen blinked plain at once.
    let mut cache = Cache::default();
    let count = TOKEN_CACHE_BLOCKS as u64;
    for key in 0..count {
        drawn(&mut cache, key, &format!("{key};"));
    }
    drawn(&mut cache, 0, "0;");
    drawn(&mut cache, count, "new");
    assert_eq!(cache.blocks.len(), TOKEN_CACHE_BLOCKS);
    assert!(cache.blocks.contains_key(&0) && !cache.blocks.contains_key(&1));
}

#[test]
fn unit_a_failed_job_leaves_the_block_as_it_is_and_is_not_repeated() {
    let mut cache = Cache::default();
    let job = drawn(&mut cache, 1, "let a;").1.unwrap();
    cache.finish(job.key, None);
    let (tokens, again) = drawn(&mut cache, 1, "let a;");
    assert!(tokens.is_empty() && again.is_none());
}

#[test]
fn regression_big_code_blocks_are_capped_by_their_bytes_too() {
    // Forty-odd large blocks in one long conversation held far more than a few hundred small ones.
    let mut cache = Cache::default();
    let big = "x".repeat(TOKEN_CACHE_BYTES / 3);
    for key in 0..6 {
        drawn(&mut cache, key, &format!("{big}{key}"));
    }
    assert!(
        cache.code_bytes() <= TOKEN_CACHE_BYTES,
        "{}",
        cache.code_bytes()
    );
    assert!(cache.blocks.len() < 6);
}

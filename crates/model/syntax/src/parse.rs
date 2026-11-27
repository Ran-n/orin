// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:44.858967
//+ Revised: 	2026/11/26 15:30:43.638796
// -----------------------------------------------------------------------------

//! Highlighting one line: running the grammar over it and collecting the coloured spans.

use super::{
    Highlighter, Line, Token,
    rules::{syntaxes, token_for},
};
use std::ops::Range;
use syntect::parsing::{ParseState, ScopeStack, ScopeStackOp};

/// Lines of more bytes than this are left plain; grammars get very slow on minified files.
pub const MAX_LINE: usize = 20_000;

impl Highlighter {
    pub(super) fn parse(
        &mut self,
        text: &str,
        (mut state, mut stack): (ParseState, ScopeStack),
    ) -> Line {
        let tokens = self.tokens(text, &mut state, &mut stack);
        Line {
            text: text.to_owned(),
            end: (state, stack),
            tokens,
        }
    }

    /// The coloured spans of `text`, leaving `state` and `stack` as they are at its end.
    fn tokens(
        &mut self,
        text: &str,
        state: &mut ParseState,
        stack: &mut ScopeStack,
    ) -> Vec<(Range<usize>, Token)> {
        // A skipped line hands the state before it to the next line, as if it were empty: a
        // comment or string it opens or closes is missed. Highlighting is a display aid, and
        // parsing a minified line can take seconds, so that error is accepted.
        if text.len() > MAX_LINE || self.failed {
            return Vec::new();
        }
        let Some(operations) = self.operations(text, state) else {
            return Vec::new();
        };
        let mut spans = Spans::new(text.len());
        let position = self.spread(operations, stack, &mut spans);
        // Past a change the stack refused, the line is left plain, as the doc of `spread` says.
        if !self.failed {
            spans.push(position..text.len(), token_for(stack));
        }
        spans.tokens
    }

    /// Adds the span before each scope change, applying the change as it goes. Returns where the
    /// last span ends; a change the stack refuses ends the coloured part there.
    fn spread(
        &mut self,
        operations: Vec<(usize, ScopeStackOp)>,
        stack: &mut ScopeStack,
        spans: &mut Spans,
    ) -> usize {
        let mut position = 0;
        for (offset, operation) in operations {
            spans.push(position..offset, token_for(stack));
            position = offset;
            if let Err(error) = stack.apply(&operation) {
                tracing::warn!(target: "orin::syntax", %error, "scope change failed; the rest is shown plain");
                self.failed = true;
                break;
            }
        }
        position
    }

    /// The scope changes the grammar finds in `text`; `None` when the grammar fails on it.
    fn operations(
        &mut self,
        text: &str,
        state: &mut ParseState,
    ) -> Option<Vec<(usize, ScopeStackOp)>> {
        match state.parse_line(&format!("{text}\n"), syntaxes()) {
            Ok(operations) => Some(operations),
            Err(error) => {
                tracing::warn!(target: "orin::syntax", %error, language = %self.syntax.name, "grammar failed; the rest is shown plain");
                self.failed = true;
                None
            }
        }
    }
}

/// The spans of one line, with neighbours of the same kind joined.
struct Spans {
    length: usize,
    tokens: Vec<(Range<usize>, Token)>,
}

impl Spans {
    fn new(length: usize) -> Self {
        Self {
            length,
            tokens: Vec::new(),
        }
    }

    fn push(&mut self, range: Range<usize>, token: Option<Token>) {
        let range = range.start.min(self.length)..range.end.min(self.length);
        let Some(token) = token.filter(|_| !range.is_empty()) else {
            return;
        };
        match self.tokens.last_mut() {
            Some((last, kind)) if *kind == token && last.end == range.start => last.end = range.end,
            _ => self.tokens.push((range, token)),
        }
    }
}

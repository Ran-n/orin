// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:44.935627
//+ Revised: 	2026/11/16 12:25:44.935627
// -----------------------------------------------------------------------------

//! Which grammar scopes are coloured as which kind of token.

use super::Token;
use std::sync::OnceLock;
use syntect::parsing::{Scope, ScopeStack, SyntaxSet};

/// Scope prefixes in priority order; the innermost scope that matches any rule decides.
const RULES: [(&str, Token); 32] = [
    ("comment", Token::Comment),
    ("punctuation.definition.comment", Token::Comment),
    ("string", Token::String),
    ("constant.character.escape", Token::Operator),
    ("constant.numeric", Token::Number),
    ("constant.language", Token::Constant),
    ("constant", Token::Constant),
    ("entity.name.function", Token::Function),
    ("support.function", Token::Function),
    ("variable.function", Token::Function),
    ("meta.function-call.identifier", Token::Function),
    ("entity.name.type", Token::Type),
    ("entity.name.class", Token::Type),
    ("entity.name.struct", Token::Type),
    ("entity.name.enum", Token::Type),
    ("entity.name.trait", Token::Type),
    ("entity.name.impl", Token::Type),
    ("support.type", Token::Type),
    ("support.class", Token::Type),
    ("storage.type", Token::Keyword),
    ("storage.modifier", Token::Keyword),
    ("keyword.operator", Token::Operator),
    ("keyword", Token::Keyword),
    ("storage", Token::Keyword),
    ("variable.language", Token::Keyword),
    ("variable.parameter", Token::Variable),
    ("variable", Token::Variable),
    ("entity.name.tag", Token::Tag),
    ("entity.other.attribute-name", Token::Attribute),
    ("markup.heading", Token::Heading),
    ("markup.underline.link", Token::Link),
    ("entity.name", Token::Type),
];

pub(super) fn syntaxes() -> &'static SyntaxSet {
    static SET: OnceLock<SyntaxSet> = OnceLock::new();
    SET.get_or_init(|| {
        let set = SyntaxSet::load_defaults_newlines();
        tracing::debug!(target: "orin::syntax", count = set.syntaxes().len(), "grammars loaded");
        set
    })
}

fn rules() -> &'static [(Scope, Token)] {
    static RULE_SCOPES: OnceLock<Vec<(Scope, Token)>> = OnceLock::new();
    RULE_SCOPES.get_or_init(|| {
        RULES
            .iter()
            .filter_map(|(prefix, token)| match Scope::new(prefix) {
                Ok(scope) => Some((scope, *token)),
                Err(error) => {
                    tracing::error!(target: "orin::syntax", %error, prefix, "highlight rule is not a scope");
                    None
                }
            })
            .collect()
    })
}

pub(super) fn token_for(stack: &ScopeStack) -> Option<Token> {
    stack.as_slice().iter().rev().find_map(|scope| {
        rules()
            .iter()
            .find(|(prefix, _)| prefix.is_prefix_of(*scope))
            .map(|(_, token)| *token)
    })
}

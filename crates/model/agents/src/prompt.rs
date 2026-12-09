// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:50.180445
//+ Revised: 	2026/11/30 05:41:50.180445
// -----------------------------------------------------------------------------

//! What one message to an agent carries: its text, the images attached, a link to each file or
//! folder it mentions, and the lines selected in the open file, embedded or quoted.

use crate::{EmbeddedText, ImageAttachment, ResourceLink};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Prompt {
    pub text: String,
    pub images: Vec<ImageAttachment>,
    pub links: Vec<ResourceLink>,
    /// Selected lines as embedded `resource` blocks, for an agent that takes embedded context.
    pub embedded: Vec<EmbeddedText>,
    /// Selected lines quoted in text blocks of their own, for an agent that doesn't.
    pub quoted: Vec<String>,
}

impl Prompt {
    /// A message of text alone.
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }
}

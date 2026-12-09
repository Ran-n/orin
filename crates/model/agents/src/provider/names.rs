/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:07:15.318112
+ Revised: 	2026/12/02 16:35:24.561804
*/

//! What each engine is called: in settings and ids, in Orin's words, and in the model picker.

use super::Provider;

impl Provider {
    /// The engine's own name, as its maker writes it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
            Self::Gemini => "Gemini CLI",
        }
    }

    /// The stable name settings, files and control ids use.
    pub fn id(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Gemini => "gemini",
        }
    }

    /// The engine named by `id`, as [`Provider::id`] writes it.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|provider| provider.id() == id)
    }

    /// The name people know the engine's models by, which Orin's model picker groups them under.
    pub fn models_name(self) -> &'static str {
        match self {
            Self::Claude => "Claude",
            Self::Codex => "ChatGPT",
            Self::Gemini => "Gemini",
        }
    }
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:40.417346
//+ Revised: 	2026/11/18 09:38:06.694030
// -----------------------------------------------------------------------------

//! Each agent's logo and brand colour.

use crate::{assets::Icon, theme};
use orin_agents::Provider;

const CLAUDE_COLOR: u32 = 0xd97757;
const GEMINI_COLOR: u32 = 0x4285f4;

/// Each agent's own brand colour for its logo; Codex's mark is drawn in the text colour.
pub fn agent_color(provider: Provider) -> u32 {
    match provider {
        Provider::Claude => CLAUDE_COLOR,
        Provider::Codex => theme::colors().text,
        Provider::Gemini => GEMINI_COLOR,
    }
}

pub fn agent_icon(provider: Provider) -> Icon {
    match provider {
        Provider::Claude => Icon::Claude,
        Provider::Codex => Icon::OpenAi,
        Provider::Gemini => Icon::Gemini,
    }
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 13:53:17.420279
//+ Revised: 	2026/11/18 13:03:46.451353
// -----------------------------------------------------------------------------

//! The offline ACP fixture the rendered tests start in place of a real agent; see
//! `orin_agents::fixture`.

fn main() -> anyhow::Result<()> {
    orin_agents::fixture::run()
}

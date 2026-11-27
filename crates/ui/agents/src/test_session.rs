// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:22:36.350966
//+ Revised: 	2026/11/23 17:22:36.350966
// -----------------------------------------------------------------------------

//! Agent sessions for component tests: a real session whose agent ends at once.

use orin_agents::{AgentSession, Provider};
use std::process::Command;

/// A session of this test program, which as an agent lists no tests and exits.
pub fn session() -> AgentSession {
    let program = std::env::current_exe().expect("the test program has a path");
    let mut command = Command::new(program);
    command.args(["--list", "no-such-test"]);
    AgentSession::spawn_command(Provider::Claude, command, &std::env::temp_dir())
        .expect("the test program starts")
}

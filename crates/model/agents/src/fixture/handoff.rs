/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:52.039759
+ Revised: 	2026/12/02 16:35:23.879227
*/

//! What the fixture does with a handoff, the conversation another engine held: it keeps its last
//! line, so a test can ask what came before, and answers as a real agent might.

use super::{
    Fixture,
    behavior::{edit_permission_request, message_chunk, thought_chunk},
    emit, update,
};

impl Fixture {
    /// The conversation another engine held: kept, answered as a real agent might (a thought, a
    /// reply and a look at a file, none of which may show), slowly in "slow-handoff", refused in
    /// "refuse-handoff", and asking to edit a file in "ask-in-handoff".
    pub(super) fn take_handoff(&mut self, handoff: &str) -> anyhow::Result<()> {
        match self.mode.as_str() {
            "refuse-handoff" => return self.fail_prompt(),
            "slow-handoff" => std::thread::sleep(std::time::Duration::from_secs(4)),
            _ => {}
        }
        self.handed = handoff.lines().last().map(str::to_owned);
        update(thought_chunk("Reading the conversation so far."))?;
        update(message_chunk("Understood."))?;
        update(self.read_call("handoff-look"))?;
        if self.mode == "ask-in-handoff" {
            update(self.tool())?;
            return emit(edit_permission_request(&self.edit_id()));
        }
        self.complete("end_turn")
    }

    /// The last line of what was handed over, so a test can tell the conversation arrived.
    pub(super) fn tell_what_came_before(&mut self) -> anyhow::Result<()> {
        let said = match &self.handed {
            Some(line) => format!("I was handed: {line}"),
            None => "Nothing was handed to me.".to_owned(),
        };
        update(message_chunk(&said))?;
        self.complete("end_turn")
    }
}

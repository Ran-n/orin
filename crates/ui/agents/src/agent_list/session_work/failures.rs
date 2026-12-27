/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:11:52.681561
+ Revised: 	2026/12/27 04:11:52.681561
*/

//! Why a session didn't start or stop: in English for the log, and as the banner says it.

use crate::texts::{launch, sessions};
use orin_agents::{Provider, full_sentence};
use orin_process::Panicked;

/// What ending a session left behind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::agent_list) enum LeftBehind {
    /// The agent's process, which could not be stopped cleanly.
    Agent,
    /// The chat's folder, which could not be deleted.
    ChatFolder,
}

impl LeftBehind {
    /// What the banner says of it.
    pub(in crate::agent_list) fn sentence(self) -> &'static str {
        match self {
            Self::Agent => sessions::stop_failed(),
            Self::ChatFolder => sessions::chat_folder_left(),
        }
    }
}

/// A chat's folder couldn't be made, so its agent didn't start. In English, for the log;
/// [`start_failure`] says it on screen.
#[derive(Debug)]
pub(super) struct ChatFolderNotMade;

impl std::fmt::Display for ChatFolderNotMade {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("The chat's folder could not be made")
    }
}

/// What caused `error`, as `{error:#}` lists it after the error itself.
fn causes_of(error: &anyhow::Error) -> String {
    let causes: Vec<String> = error.chain().skip(1).map(ToString::to_string).collect();
    causes.join(": ")
}

/// Why `provider` didn't start, with what caused it, in the language in use.
pub(in crate::agent_list) fn start_failure(provider: Provider, error: &anyhow::Error) -> String {
    let reason = if error.is::<ChatFolderNotMade>() {
        launch::chat_folder_not_made(causes_of(error))
    } else if error.is::<Panicked>() {
        launch::stopped_unexpectedly().to_owned()
    } else {
        full_sentence(error)
    };
    launch::not_started(provider.label(), reason)
}

#[cfg(test)]
mod tests {
    use super::{ChatFolderNotMade, Panicked, start_failure};
    use anyhow::Context as _;
    use orin_agents::Provider;
    use orin_i18n::{Language, within};

    #[test]
    fn unit_a_failed_start_is_said_in_the_language_in_use_and_logged_in_english() {
        let broken = Err::<(), _>(std::io::Error::other("disk gone")).context(ChatFolderNotMade);
        let folder = broken.unwrap_err();
        let panicked = anyhow::Error::from(Panicked);
        for error in [&folder, &panicked, &anyhow::anyhow!("not ours")] {
            let said = start_failure(Provider::Codex, error);
            assert_eq!(
                said,
                format!("{} could not start: {error:#}", Provider::Codex.label())
            );
        }
        within(Language::Galician, || {
            let said = start_failure(Provider::Codex, &folder);
            assert!(
                said.ends_with("Non se puido crear o cartafol da conversa: disk gone"),
                "{said}"
            );
            let said = start_failure(Provider::Codex, &panicked);
            assert!(
                said.ends_with("a operación parou inesperadamente"),
                "{said}"
            );
            assert_eq!(folder.to_string(), "The chat's folder could not be made");
        });
    }
}

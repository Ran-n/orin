// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:15:09.593524
//+ Revised: 	2026/11/23 17:15:09.593524
// -----------------------------------------------------------------------------

//! The command a tool call runs, read from its input the same way wherever it is shown: the
//! conversation's IN row and the approval request must never name different commands.

use serde_json::Value;

/// The fields agents put a command in, best first.
const COMMAND_FIELDS: [&str; 2] = ["command", "cmd"];

/// The command in `input` as one line of text: a string as it is, or every argument of a list,
/// quoted where its end would not be clear. `None` when the input names none.
pub fn command_text(input: &Value) -> Option<String> {
    COMMAND_FIELDS
        .iter()
        .find_map(|field| as_command(&input[*field]))
        .filter(|command| !command.trim().is_empty())
}

fn as_command(command: &Value) -> Option<String> {
    match command {
        Value::String(command) => Some(command.clone()),
        Value::Array(parts) => Some(parts.iter().map(argument).collect::<Vec<_>>().join(" ")),
        _ => None,
    }
}

/// One argument; an empty one, or one with spaces or quotes, in quotes.
fn argument(part: &Value) -> String {
    match part {
        Value::String(text) if is_plain(text) => text.clone(),
        other => other.to_string(),
    }
}

fn is_plain(text: &str) -> bool {
    !text.is_empty()
        && !text
            .chars()
            .any(|character| character.is_whitespace() || matches!(character, '"' | '\''))
}

#[cfg(test)]
mod tests {
    use super::command_text;
    use serde_json::json;

    #[test]
    fn unit_a_command_is_read_from_either_field_agents_use() {
        assert_eq!(
            command_text(&json!({"command": "cargo test"})).as_deref(),
            Some("cargo test")
        );
        assert_eq!(
            command_text(&json!({"cmd": "cargo test"})).as_deref(),
            Some("cargo test")
        );
        for none in [
            json!({}),
            json!({"command": 3}),
            json!({"command": " "}),
            json!("text"),
        ] {
            assert_eq!(command_text(&none), None, "{none}");
        }
    }

    #[test]
    fn regression_every_argument_is_shown_and_its_ends_are_clear() {
        // Arguments that aren't text used to be left out of what was approved.
        assert_eq!(
            command_text(&json!({"command": ["git", "push", 7]})).as_deref(),
            Some("git push 7")
        );
        assert_eq!(
            command_text(&json!({"command": ["rm", "-rf", "a b", ""]})).as_deref(),
            Some(r#"rm -rf "a b" """#)
        );
    }
}

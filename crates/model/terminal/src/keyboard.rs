// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:17:17.912781
//+ Revised: 	2026/11/24 07:48:01.712220
// -----------------------------------------------------------------------------

//! Encode terminal control keys independently of the desktop event system, as xterm sends them.
//!
//! Doesn't own: which keys the window keeps for itself (copy, paste, history; `orin-ui-terminal`).

const ESCAPE: u8 = 27;
const DELETE: u8 = 127;
const BACKSPACE: u8 = 8;
/// What GPUI names the space bar.
const SPACE: &str = "space";

/// How a named key is written: each shape takes held modifiers its own way.
#[derive(Clone, Copy)]
enum Shape {
    /// The same bytes whatever is held, except that Alt puts an escape before them.
    Fixed(&'static [u8]),
    /// `ESC [ letter`, or `ESC O letter` in application mode; arrows, Home and End.
    Cursor(u8),
    /// `ESC O letter`; F1 to F4.
    Function(u8),
    /// `ESC [ number ~`.
    Numbered(u8),
}

const KEYS: &[(&str, Shape)] = &[
    ("enter", Shape::Fixed(b"\r")),
    ("backspace", Shape::Fixed(&[DELETE])),
    ("escape", Shape::Fixed(&[ESCAPE])),
    ("tab", Shape::Fixed(b"\t")),
    ("up", Shape::Cursor(b'A')),
    ("down", Shape::Cursor(b'B')),
    ("right", Shape::Cursor(b'C')),
    ("left", Shape::Cursor(b'D')),
    ("end", Shape::Cursor(b'F')),
    ("home", Shape::Cursor(b'H')),
    ("insert", Shape::Numbered(2)),
    ("delete", Shape::Numbered(3)),
    ("pageup", Shape::Numbered(5)),
    ("pagedown", Shape::Numbered(6)),
    ("f1", Shape::Function(b'P')),
    ("f2", Shape::Function(b'Q')),
    ("f3", Shape::Function(b'R')),
    ("f4", Shape::Function(b'S')),
    ("f5", Shape::Numbered(15)),
    ("f6", Shape::Numbered(17)),
    ("f7", Shape::Numbered(18)),
    ("f8", Shape::Numbered(19)),
    ("f9", Shape::Numbered(20)),
    ("f10", Shape::Numbered(21)),
    ("f11", Shape::Numbered(23)),
    ("f12", Shape::Numbered(24)),
];

/// The modifier keys held with a key press.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub control: bool,
    pub alt: bool,
    pub shift: bool,
}

impl Modifiers {
    /// xterm's number for the held modifiers; 1 means none.
    fn parameter(self) -> u8 {
        1 + u8::from(self.shift) + 2 * u8::from(self.alt) + 4 * u8::from(self.control)
    }
}

/// What the arrow keys send, as the program in the terminal asked (DECCKM).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CursorKeys {
    /// `ESC [ A` and the like.
    #[default]
    Normal,
    /// `ESC O A` and the like, which full-screen programs ask for.
    Application,
}

/// How pasted text is sent, as the program in the terminal asked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PasteMode {
    /// The text alone.
    #[default]
    Plain,
    /// The text between `ESC [200~` and `ESC [201~`, so the program can tell it was pasted.
    Bracketed,
}

/// The bytes a key press sends; `None` for a key the terminal has no sequence for.
pub fn encode(key: &str, modifiers: Modifiers, cursor_keys: CursorKeys) -> Option<Vec<u8>> {
    let character = if key == SPACE { " " } else { key };
    if character.len() == 1 {
        return encode_character(character.as_bytes()[0], modifiers);
    }
    let (_, shape) = KEYS.iter().find(|(name, _)| *name == key)?;
    Some(encode_shape(key, *shape, modifiers, cursor_keys))
}

/// A character sends a sequence only with Ctrl or Alt held; alone it is typed as text.
fn encode_character(character: u8, modifiers: Modifiers) -> Option<Vec<u8>> {
    let byte = match (modifiers.control, modifiers.alt) {
        (true, _) => control_code(character)?,
        (false, true) if modifiers.shift => character.to_ascii_uppercase(),
        (false, true) => character,
        (false, false) => return None,
    };
    Some(if modifiers.alt {
        vec![ESCAPE, byte]
    } else {
        vec![byte]
    })
}

/// The control character Ctrl makes of a single key, such as Ctrl+C.
fn control_code(key: u8) -> Option<u8> {
    match key.to_ascii_uppercase() {
        character @ b'@'..=b'_' => Some(character & 0x1f),
        b' ' => Some(0),
        b'/' => Some(0x1f),
        b'?' => Some(DELETE),
        _ => None,
    }
}

fn encode_shape(key: &str, shape: Shape, modifiers: Modifiers, cursor_keys: CursorKeys) -> Vec<u8> {
    let parameter = modifiers.parameter();
    let held = parameter > 1;
    match shape {
        Shape::Fixed(bytes) => encode_fixed(key, bytes, modifiers),
        Shape::Cursor(letter) | Shape::Function(letter) if held => {
            format!("\x1b[1;{parameter}{}", char::from(letter)).into_bytes()
        }
        Shape::Cursor(letter) if cursor_keys == CursorKeys::Normal => vec![ESCAPE, b'[', letter],
        Shape::Cursor(letter) | Shape::Function(letter) => vec![ESCAPE, b'O', letter],
        Shape::Numbered(number) if held => format!("\x1b[{number};{parameter}~").into_bytes(),
        Shape::Numbered(number) => format!("\x1b[{number}~").into_bytes(),
    }
}

fn encode_fixed(key: &str, bytes: &[u8], modifiers: Modifiers) -> Vec<u8> {
    let mut encoded = match key {
        "tab" if modifiers.shift => b"\x1b[Z".to_vec(),
        "backspace" if modifiers.control => vec![BACKSPACE],
        _ => bytes.to_vec(),
    };
    if modifiers.alt {
        encoded.insert(0, ESCAPE);
    }
    encoded
}

/// The bytes pasting `text` sends. Escapes are dropped (as bytes and as the 8-bit `CSI`), so text
/// can't end the bracket around it or control the terminal; line breaks become the carriage return
/// Enter sends, as other terminals do: a line feed is Ctrl+J, which Windows shells don't run a
/// command on and raw programs give meanings of their own.
pub fn paste(text: &str, mode: PasteMode) -> Vec<u8> {
    let text = text
        .replace(['\u{1b}', '\u{9b}'], "")
        .replace("\r\n", "\r")
        .replace('\n', "\r");
    match mode {
        PasteMode::Bracketed => format!("\x1b[200~{text}\x1b[201~").into_bytes(),
        PasteMode::Plain => text.into_bytes(),
    }
}

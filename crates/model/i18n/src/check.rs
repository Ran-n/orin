/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:16:19.681576
+ Revised: 	2026/12/27 03:16:19.681576
*/

//! What every crate's texts are checked for, in a test: the same values in every language, and the
//! same ends (a space, an ellipsis, a full stop), which code that joins texts relies on.

/// A text: its name, in English, in Galician.
pub type Text = (&'static str, &'static str, &'static str);

/// Panics naming every text whose languages don't match.
pub fn texts(all: &[Text]) {
    let wrong: Vec<String> = all.iter().filter_map(problem).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn problem(&(name, english, galician): &Text) -> Option<String> {
    if english.trim().is_empty() || galician.trim().is_empty() {
        return Some(format!("{name} is empty in a language"));
    }
    if values(english) != values(galician) {
        return Some(format!(
            "{name} doesn't name the same values: {english:?}, {galician:?}"
        ));
    }
    (ends(english) != ends(galician)).then_some(format!(
        "{name} doesn't end the same way: {english:?}, {galician:?}"
    ))
}

/// The values a text names, in order of name, each once.
fn values(text: &str) -> Vec<&str> {
    let named = text.split('{').skip(1);
    let mut names: Vec<&str> = named.filter_map(|rest| rest.split('}').next()).collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// A space at either end, and the sentence's last mark.
fn ends(text: &str) -> (bool, bool, Option<char>) {
    let last = text.trim_end().chars().last();
    let mark = last.filter(|character| ".:…?!".contains(*character));
    (text.starts_with(' '), text.ends_with(' '), mark)
}

#[cfg(test)]
mod tests {
    use super::problem;

    #[test]
    fn unit_languages_that_dont_match_are_named() {
        assert_eq!(problem(&("a", "Open {file}.", "Abre {file}.")), None);
        for wrong in [
            ("a", "Open", " "),
            ("a", "Open {file}", "Abre {ficheiro}"),
            ("a", "Opening…", "Abrindo"),
            ("a", "Open ", "Abrir"),
        ] {
            assert!(problem(&wrong).is_some(), "{wrong:?}");
        }
    }
}

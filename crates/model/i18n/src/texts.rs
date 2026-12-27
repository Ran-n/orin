/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:16:19.800658
+ Revised: 	2026/12/27 04:00:16.855347
*/

//! The macro that makes a crate's texts.

/// Functions that say a text in the language in use, with every language side by side:
///
/// ```
/// orin_i18n::texts! {
///     /// Beside a folder without Git.
///     not_git { "Not a Git repository", "Non é un repositorio Git" }
///     /// The banner's offer.
///     available(version) { "Orin {version} is available.", "Orin {version} está dispoñible." }
///     /// Below the list.
///     files(count: number) {
///         "{count} file" | "{count} files",
///         "{count} ficheiro" | "{count} ficheiros"
///     }
/// }
/// assert_eq!(not_git(), "Not a Git repository");
/// assert_eq!(available("9.1.0"), "Orin 9.1.0 is available.");
/// assert_eq!(files(1), "1 file");
/// ```
///
/// A text without values is a `&'static str`; one with values is a `String` and takes anything that
/// can be displayed, each named in both languages. One that counts takes its `usize` first, marked
/// `: number`, then other values, and has a text for one and a text for any other number. `ALL` lists
/// them for [`check::texts`](crate::check::texts), which each crate's tests call.
#[macro_export]
macro_rules! texts {
    ($($body:tt)*) => {
        $crate::one_text! { [] $($body)* }
    };
}

/// [`texts!`], a text at a time, gathering the list of them.
#[doc(hidden)]
#[macro_export]
macro_rules! one_text {
    ([$($all:tt)*]) => {
        /// Every text here, by its name and its languages, for the test that compares them.
        #[cfg(test)]
        pub(crate) const ALL: &[$crate::check::Text] = &[$($all)*];
    };
    ([$($all:tt)*] $(#[$doc:meta])* $name:ident { $en:literal, $gl:literal $(,)? } $($rest:tt)*) => {
        $(#[$doc])*
        pub fn $name() -> &'static str {
            match $crate::current() {
                $crate::Language::English => $en,
                $crate::Language::Galician => $gl,
            }
        }
        $crate::one_text! { [$($all)* (stringify!($name), $en, $gl),] $($rest)* }
    };
    ([$($all:tt)*] $(#[$doc:meta])* $name:ident($count:ident: number $(, $value:ident)* $(,)?) {
        $en:literal | $en_many:literal, $gl:literal | $gl_many:literal $(,)?
    } $($rest:tt)*) => {
        $(#[$doc])*
        pub fn $name($count: usize $(, $value: impl ::std::fmt::Display)*) -> String {
            match ($crate::current(), $count) {
                ($crate::Language::English, 1) => format!($en),
                ($crate::Language::English, _) => format!($en_many),
                ($crate::Language::Galician, 1) => format!($gl),
                ($crate::Language::Galician, _) => format!($gl_many),
            }
        }
        $crate::one_text! {
            [$($all)* (stringify!($name), $en, $gl), (stringify!($name), $en_many, $gl_many),]
            $($rest)*
        }
    };
    ([$($all:tt)*] $(#[$doc:meta])* $name:ident($($value:ident),+ $(,)?) {
        $en:literal, $gl:literal $(,)?
    } $($rest:tt)*) => {
        $(#[$doc])*
        pub fn $name($($value: impl ::std::fmt::Display),+) -> String {
            match $crate::current() {
                $crate::Language::English => format!($en),
                $crate::Language::Galician => format!($gl),
            }
        }
        $crate::one_text! { [$($all)* (stringify!($name), $en, $gl),] $($rest)* }
    };
}

#[cfg(test)]
mod tests {
    use crate::{Language, within};

    crate::texts! {
        /// Without values.
        plain { "Close", "Pechar" }
        /// With values, in another order.
        moved(file, folder) { "Moved {file} to {folder}", "En {folder} está agora {file}" }
        /// With a number.
        files(count: number, folder) {
            "{count} file in {folder}" | "{count} files in {folder}",
            "{count} ficheiro en {folder}" | "{count} ficheiros en {folder}"
        }
    }

    #[test]
    fn unit_texts_are_said_in_the_language_in_use() {
        crate::check::texts(ALL);
        assert_eq!((plain(), moved("a", "b")), ("Close", "Moved a to b".into()));
        assert_eq!(
            (files(1, "x"), files(0, "x")),
            ("1 file in x".into(), "0 files in x".into())
        );
        within(Language::Galician, || {
            assert_eq!(
                (plain(), moved("a", "b")),
                ("Pechar", "En b está agora a".into())
            );
            assert_eq!(files(1, "x"), "1 ficheiro en x");
            assert_eq!(files(2, "x"), "2 ficheiros en x");
        });
    }
}

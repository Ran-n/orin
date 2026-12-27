/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:49:33.162990
+ Revised: 	2026/12/27 03:56:39.703522
*/

//! What stopped a request to a forge. The English is `orin-http`'s, word for word (a test compares
//! them), but as a type, so it can be said in another language.

use crate::texts::network as texts;
use orin_http::proxy::Unusable;
use std::io::{self, ErrorKind};

/// What stopped a request, without URLs or headers, so nothing private reaches logs or the screen.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum NetworkFault {
    #[error("the request timed out")]
    TimedOut,
    #[error("the server couldn't be found")]
    HostNotFound,
    #[error("the connection failed")]
    NotConnected,
    #[error("the answer was too large")]
    AnswerTooLarge,
    #[error("the server didn't use HTTPS")]
    NotHttps,
    #[error("the secure connection failed")]
    NotSecure,
    #[error("the connection broke ({0})")]
    ConnectionBroke(ErrorKind),
    #[error("the download broke off ({0})")]
    DownloadBroke(ErrorKind),
    #[error("the request failed")]
    Failed,
    /// A download that went on past its limit, in minutes.
    #[error("the download took longer than {0} minutes")]
    TookTooLong(u64),
    /// A defect of Orin's own ended the check.
    #[error("the check stopped unexpectedly")]
    Stopped,
    #[error("{}", Unusable(.0))]
    Proxy(&'static str),
    /// In the words of whoever refused it.
    #[error("{0}")]
    Said(String),
}

impl NetworkFault {
    /// Why reading a download failed. The HTTP client hands its own errors over as [`io::Error`]s of no
    /// particular kind, so they are unwrapped first.
    pub(crate) fn of_reading(error: io::Error) -> Self {
        match error.downcast::<ureq::Error>() {
            Ok(error) => error.into(),
            Err(error) => Self::DownloadBroke(error.kind()),
        }
    }

    /// The reason in the language in use, to put in a longer sentence.
    pub fn sentence(&self) -> String {
        match self {
            Self::TimedOut => texts::timed_out().into(),
            Self::HostNotFound => texts::host_not_found().into(),
            Self::NotConnected => texts::not_connected().into(),
            Self::AnswerTooLarge => texts::answer_too_large().into(),
            Self::NotHttps => texts::not_https().into(),
            Self::NotSecure => texts::not_secure().into(),
            Self::ConnectionBroke(kind) => texts::connection_broke(kind),
            Self::DownloadBroke(kind) => texts::download_broke(kind),
            Self::Failed => texts::failed().into(),
            Self::TookTooLong(minutes) => texts::took_too_long(minutes),
            Self::Stopped => texts::stopped().into(),
            Self::Proxy(variable) => texts::proxy(variable),
            Self::Said(words) => words.clone(),
        }
    }
}

impl From<ureq::Error> for NetworkFault {
    fn from(error: ureq::Error) -> Self {
        match error {
            ureq::Error::Timeout(_) => Self::TimedOut,
            ureq::Error::HostNotFound => Self::HostNotFound,
            ureq::Error::ConnectionFailed => Self::NotConnected,
            ureq::Error::BodyExceedsLimit(_) => Self::AnswerTooLarge,
            ureq::Error::RequireHttpsOnly(_) => Self::NotHttps,
            ureq::Error::Io(error) => Self::ConnectionBroke(error.kind()),
            ureq::Error::Tls(_) | ureq::Error::Rustls(_) => Self::NotSecure,
            _ => Self::Failed,
        }
    }
}

impl From<Unusable> for NetworkFault {
    fn from(Unusable(variable): Unusable) -> Self {
        Self::Proxy(variable)
    }
}

impl From<String> for NetworkFault {
    fn from(words: String) -> Self {
        Self::Said(words)
    }
}

impl From<&str> for NetworkFault {
    fn from(words: &str) -> Self {
        Self::Said(words.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::{NetworkFault, Unusable};
    use orin_i18n::{Language, within};
    use std::io::{self, ErrorKind};

    #[test]
    fn unit_a_fault_reads_as_orin_http_words_it() {
        let each: [fn() -> ureq::Error; 7] = [
            || ureq::Error::Timeout(ureq::Timeout::Global),
            || ureq::Error::HostNotFound,
            || ureq::Error::ConnectionFailed,
            || ureq::Error::BodyExceedsLimit(10),
            || ureq::Error::RequireHttpsOnly("http://x".into()),
            || ureq::Error::Io(ErrorKind::ConnectionReset.into()),
            || ureq::Error::Tls("no certificate"),
        ];
        for error in each {
            let words = NetworkFault::from(error()).to_string();
            assert_eq!(words, orin_http::failure(error()));
        }
        let other = || ureq::Error::BadUri("x".into());
        assert_eq!(NetworkFault::from(other()), NetworkFault::Failed);
        assert_eq!(
            NetworkFault::Failed.to_string(),
            orin_http::failure(other())
        );
    }

    #[test]
    fn unit_a_refused_proxy_is_named_in_the_language_in_use() {
        let fault = NetworkFault::from(Unusable("ALL_PROXY"));
        assert_eq!(fault.to_string(), Unusable("ALL_PROXY").to_string());
        assert_eq!(fault.sentence(), fault.to_string());
        let galician = within(Language::Galician, || fault.sentence());
        assert_eq!(
            galician,
            "ALL_PROXY non indica un proxy que Orin poida usar"
        );
    }

    #[test]
    fn unit_a_reading_that_broke_reads_as_orin_http_words_it() {
        let each: [fn() -> io::Error; 2] = [
            || io::Error::other(ureq::Error::HostNotFound),
            || ErrorKind::UnexpectedEof.into(),
        ];
        for error in each {
            let words = NetworkFault::of_reading(error()).to_string();
            assert_eq!(words, orin_http::read_failure(error()));
        }
    }
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:28:00.344976
//+ Revised: 	2026/11/29 23:28:00.344976
// -----------------------------------------------------------------------------

//! How a failed request reads: a short reason without URLs or headers, so nothing private reaches
//! logs or the screen.

use std::io;

/// The reason `error` stopped a request.
pub fn failure(error: ureq::Error) -> String {
    match error {
        ureq::Error::Timeout(_) => "the request timed out".into(),
        ureq::Error::HostNotFound => "the server couldn't be found".into(),
        ureq::Error::ConnectionFailed => "the connection failed".into(),
        ureq::Error::BodyExceedsLimit(_) => "the answer was too large".into(),
        ureq::Error::RequireHttpsOnly(_) => "the server didn't use HTTPS".into(),
        ureq::Error::Io(error) => format!("the connection broke ({})", error.kind()),
        ureq::Error::Tls(_) | ureq::Error::Rustls(_) => "the secure connection failed".into(),
        _ => "the request failed".into(),
    }
}

/// Why reading an answer's body failed. The HTTP client hands its own errors (a stalled server, a
/// broken secure connection) over as [`io::Error`]s of no particular kind, so they are unwrapped
/// first.
pub fn read_failure(error: io::Error) -> String {
    match error.downcast::<ureq::Error>() {
        Ok(error) => failure(error),
        Err(error) => format!("the download broke off ({})", error.kind()),
    }
}

#[cfg(test)]
mod tests {
    use super::{failure, read_failure};
    use std::io;

    #[test]
    fn unit_each_fault_has_its_own_sentence() {
        assert_eq!(
            failure(ureq::Error::HostNotFound),
            "the server couldn't be found"
        );
        assert_eq!(
            failure(ureq::Error::ConnectionFailed),
            "the connection failed"
        );
        assert_eq!(
            failure(ureq::Error::BodyExceedsLimit(10)),
            "the answer was too large"
        );
        assert_eq!(
            failure(ureq::Error::RequireHttpsOnly("http://x".into())),
            "the server didn't use HTTPS"
        );
        let broke = failure(ureq::Error::Io(io::ErrorKind::ConnectionReset.into()));
        assert!(broke.starts_with("the connection broke"), "{broke}");
    }

    #[test]
    fn unit_a_read_failure_of_the_client_reads_as_the_client_s() {
        let wrapped = io::Error::other(ureq::Error::HostNotFound);
        assert_eq!(read_failure(wrapped), "the server couldn't be found");
        let plain = io::Error::from(io::ErrorKind::UnexpectedEof);
        assert!(read_failure(plain).starts_with("the download broke off"));
    }
}

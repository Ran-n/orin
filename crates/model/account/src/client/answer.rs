// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:57.504456
//+ Revised: 	2026/11/30 03:59:37.543321
// -----------------------------------------------------------------------------

//! Reading an answer: its status, its wait after a rate limit, its `ETag`, and its body of at most
//! 64 KiB (more for a picture), then what it means: the expected answer, or the error it names.

use crate::{
    error::{AccountError, Code},
    wire::ErrorAnswer,
};
use serde::de::DeserializeOwned;

/// The largest answer read; the service's are a few hundred bytes, but for a picture.
pub(super) const MAX_ANSWER: u64 = 64 * 1024;
const TOO_MANY_ATTEMPTS: u16 = 429;

/// An answer as it came back.
pub(super) struct Reply {
    pub(super) status: u16,
    retry_after: Option<u64>,
    /// The `ETag`, for a picture.
    pub(super) etag: Option<String>,
    pub(super) body: Vec<u8>,
}

impl Reply {
    /// The answer's status, wait and body; a body that is cut off means the service couldn't be
    /// heard properly, which reads as unreachable.
    pub(super) fn read(
        mut response: ureq::http::Response<ureq::Body>,
        limit: u64,
    ) -> Result<Self, AccountError> {
        let status = response.status().as_u16();
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(|value| value.trim().to_owned())
        };
        let retry_after = header("retry-after").and_then(|value| value.parse().ok());
        let etag = header("etag");
        let body = response
            .body_mut()
            .with_config()
            .limit(limit)
            .read_to_vec()
            .map_err(|error| match error {
                // A server that answers far more than the service ever does isn't it.
                ureq::Error::BodyExceedsLimit(_) => AccountError::Unreadable,
                error => AccountError::Unreachable(orin_http::failure(error)),
            })?;
        Ok(Self {
            status,
            retry_after,
            etag,
            body,
        })
    }

    /// The error this answer names, when its status isn't `expected`.
    pub(super) fn refusal(&self) -> AccountError {
        if self.status == TOO_MANY_ATTEMPTS {
            return AccountError::TooManyAttempts {
                retry_after: self.retry_after,
            };
        }
        let Ok(answer) = serde_json::from_slice::<ErrorAnswer>(&self.body) else {
            return AccountError::Unexpected {
                status: self.status,
                code: String::new(),
            };
        };
        match Code::named(&answer.error.code) {
            Some(code) => AccountError::Service(code),
            None => AccountError::Unexpected {
                status: self.status,
                code: answer.error.code,
            },
        }
    }
}

/// The body of an answer with status `expected`, read as `T`.
pub(super) fn expect_json<T: DeserializeOwned>(
    reply: Reply,
    expected: u16,
) -> Result<T, AccountError> {
    if reply.status != expected {
        return Err(reply.refusal());
    }
    serde_json::from_slice(&reply.body).map_err(|_| AccountError::Unreadable)
}

/// An answer with status `expected` and nothing to read.
pub(super) fn expect_empty(reply: Reply, expected: u16) -> Result<(), AccountError> {
    if reply.status == expected {
        Ok(())
    } else {
        Err(reply.refusal())
    }
}

//! Implementations of the domain ports that need no I/O of their own.

pub mod local;
pub mod systemone;

use crate::domain::contracts::{BackendError, HttpError, HttpReply};

/// A request that got no reply at all.
fn not_sent(error: HttpError) -> BackendError {
    match error {
        HttpError::Unreachable(why) => BackendError::Unreachable(why),
        HttpError::Timeout => BackendError::Timeout,
        HttpError::Transport(why) => BackendError::Server(why),
    }
}

/// What a status other than 200 means. The status only: a validation error may
/// echo the request, and the request carries state text the ledger must never
/// hold.
fn check_status(reply: &HttpReply) -> Result<(), BackendError> {
    match reply.status {
        200 => Ok(()),
        401 | 403 => Err(BackendError::Auth),
        400 | 422 => Err(BackendError::Rejected(format!("HTTP {}", reply.status))),
        429 | 503 | 529 => Err(BackendError::Busy {
            retry_after_secs: reply.retry_after_secs,
        }),
        status => Err(BackendError::Server(format!("HTTP {status}"))),
    }
}

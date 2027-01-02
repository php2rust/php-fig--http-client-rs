//! `ClientExceptionInterface`: what every HTTP client exception implements.
//!
//! Upstream: psr/http-client src/ClientExceptionInterface.php

use std::error;

use crate::network_exception::NetworkExceptionInterface;
use crate::request_exception::RequestExceptionInterface;

/// `Psr\Http\Client\ClientExceptionInterface`, which extends `\Throwable`
/// (here [`error::Error`]).
///
/// The `as_*()` methods are `instanceof` for the two narrower interfaces:
/// an exception that implements one returns itself.
pub trait ClientExceptionInterface: error::Error {
    /// `$e instanceof RequestExceptionInterface`: `Some` when the request
    /// is not valid, or an error happened with it.
    fn as_request_exception(&self) -> Option<&dyn RequestExceptionInterface> {
        None
    }

    /// `$e instanceof NetworkExceptionInterface`: `Some` when the network
    /// failed, so there is no response.
    fn as_network_exception(&self) -> Option<&dyn NetworkExceptionInterface> {
        None
    }
}

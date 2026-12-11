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
    /// `$e instanceof RequestExceptionInterface`.
    fn as_request_exception(&self) -> Option<&dyn RequestExceptionInterface> {
        None
    }

    /// `$e instanceof NetworkExceptionInterface`.
    fn as_network_exception(&self) -> Option<&dyn NetworkExceptionInterface> {
        None
    }
}

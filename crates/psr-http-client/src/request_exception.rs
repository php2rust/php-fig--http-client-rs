//! `RequestExceptionInterface`: the request failed.
//!
//! Upstream: psr/http-client src/RequestExceptionInterface.php

use psr_http_message::RequestInterface;

use crate::client_exception::ClientExceptionInterface;

/// `Psr\Http\Client\RequestExceptionInterface`: the request is invalid (for
/// example, the method is missing) or a run-time error happened with it
/// (for example, the body stream is not seekable).
pub trait RequestExceptionInterface: ClientExceptionInterface {
    /// `getRequest()`: the request, which MAY be another object than the
    /// one given to `sendRequest()`.
    fn get_request(&self) -> &dyn RequestInterface;
}

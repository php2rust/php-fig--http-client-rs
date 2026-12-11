//! `ClientInterface`: sends a PSR-7 request and returns a PSR-7 response.
//!
//! Upstream: psr/http-client src/ClientInterface.php

use psr_http_message::{RequestInterface, ResponseInterface};

use crate::client_exception::ClientExceptionInterface;

/// `Psr\Http\Client\ClientInterface`.
///
/// `R` is the request type the client accepts; the default,
/// `dyn RequestInterface`, accepts every request.
pub trait ClientInterface<R: RequestInterface + ?Sized = dyn RequestInterface> {
    /// The response type the client returns.
    type Response: ResponseInterface;

    /// The exception type the client throws.
    type Error: ClientExceptionInterface;

    /// `sendRequest()`: sends the request and returns the response.
    ///
    /// Errs with a `ClientExceptionInterface` when an error happens while
    /// the request is processed. A response with a 4xx or 5xx status code
    /// is a response, not an error.
    fn send_request(&self, request: &R) -> Result<Self::Response, Self::Error>;
}

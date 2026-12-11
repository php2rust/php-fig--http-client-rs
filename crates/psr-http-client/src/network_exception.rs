//! `NetworkExceptionInterface`: the request could not be completed because
//! of a network issue.
//!
//! Upstream: psr/http-client src/NetworkExceptionInterface.php

use psr_http_message::RequestInterface;

use crate::client_exception::ClientExceptionInterface;

/// `Psr\Http\Client\NetworkExceptionInterface`: no response was received,
/// for example because the host name cannot be resolved or the connection
/// failed.
pub trait NetworkExceptionInterface: ClientExceptionInterface {
    /// `getRequest()`: the request, which MAY be another object than the
    /// one given to `sendRequest()`.
    fn get_request(&self) -> &dyn RequestInterface;
}

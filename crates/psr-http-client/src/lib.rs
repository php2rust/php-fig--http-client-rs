//! Port of psr/http-client (PSR-18): the interface of an HTTP client that
//! sends a PSR-7 request and returns a PSR-7 response, and the interfaces
//! of the exceptions it throws.
//!
//! [`ClientInterface`] is generic over the request type, with
//! `dyn RequestInterface` as the default, so one client can accept any
//! request, as a PHP client does. The response type is an associated type:
//! psr-http-message responses are concrete types (their `with*()` methods
//! return `Self`). The error type is an associated type too, and it
//! implements [`ClientExceptionInterface`]; `instanceof` checks for the
//! two narrower exception interfaces are its `as_*()` methods.
//!
//! psr/http-client copyright (c) 2017 PHP Framework Interoperability
//! Group; MIT.
//!
//! Upstream: none

#![forbid(unsafe_code)]

pub mod client;
pub mod client_exception;
pub mod network_exception;
pub mod request_exception;

pub use client::ClientInterface;
pub use client_exception::ClientExceptionInterface;
pub use network_exception::NetworkExceptionInterface;
pub use request_exception::RequestExceptionInterface;

/// `Psr\Http\Client\ClientInterface`.
pub const CLIENT_INTERFACE: &str = "Psr\\Http\\Client\\ClientInterface";
/// `Psr\Http\Client\ClientExceptionInterface`.
pub const CLIENT_EXCEPTION_INTERFACE: &str = "Psr\\Http\\Client\\ClientExceptionInterface";
/// `Psr\Http\Client\NetworkExceptionInterface`.
pub const NETWORK_EXCEPTION_INTERFACE: &str = "Psr\\Http\\Client\\NetworkExceptionInterface";
/// `Psr\Http\Client\RequestExceptionInterface`.
pub const REQUEST_EXCEPTION_INTERFACE: &str = "Psr\\Http\\Client\\RequestExceptionInterface";

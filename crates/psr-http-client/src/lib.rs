//! An unofficial Rust port of
//! [psr/http-client](https://github.com/php-fig/http-client) 1.0.3: the PSR-18
//! interfaces of an HTTP client and its errors as Rust traits.
//!
//! ```
//! # use psr_http_message as php2rs_php_fig_http_message;
//! use php2rs_php_fig_http_client::ClientInterface;
//! use php2rs_php_fig_http_message::{RequestInterface, ResponseInterface};
//!
//! /// Works with every client that has the PSR-18 interface.
//! fn is_found<R: RequestInterface, C: ClientInterface<R>>(
//!     client: &C,
//!     request: &R,
//! ) -> Result<bool, C::Error> {
//!     // A 404 answer is a response, not an error.
//!     Ok(client.send_request(request)?.get_status_code() != 404)
//! }
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/php-fig--http-client-rs/blob/main/docs/differences.md
//!
//! [`ClientInterface`] is generic over the request type, with
//! `dyn RequestInterface` as the default, so one client can accept any
//! request, as a PHP client does. The response type is an associated type:
//! PSR-7 responses are concrete types (their `with*()` methods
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

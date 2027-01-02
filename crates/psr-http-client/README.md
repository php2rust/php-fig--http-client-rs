<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-php-fig-http-client

An unofficial Rust port of
[psr/http-client](https://github.com/php-fig/http-client) 1.0.3: the PSR-18
interfaces of an HTTP client and its errors as Rust traits.

[Documentation](https://docs.rs/php2rs-php-fig-http-client) ·
[Source](https://github.com/php2rust/php-fig--http-client-rs/tree/main/crates/psr-http-client) ·
[Original PHP package](https://github.com/php-fig/http-client)

```toml
[dependencies]
php2rs-php-fig-http-client = "0.1.0"
php2rs-php-fig-http-message = "0.1.0"
```

```rust
use php2rs_php_fig_http_client::ClientInterface;
use php2rs_php_fig_http_message::{RequestInterface, ResponseInterface};

/// Works with every client that has the PSR-18 interface.
fn is_found<R: RequestInterface, C: ClientInterface<R>>(
    client: &C,
    request: &R,
) -> Result<bool, C::Error> {
    // A 404 answer is a response, not an error.
    Ok(client.send_request(request)?.get_status_code() != 404)
}
```

Not affiliated with or endorsed by PHP-FIG (the PHP Framework Interoperability
Group). MIT, as the original: see LICENSE and LICENSE-UPSTREAM for the
licenses and copyright notices.

| Contract | Source | Evidence |
|---|---|---|
| `ClientInterface`: `sendRequest()`; a 4xx or 5xx status is a response | `ClientInterface.php` | `tests/main.rs` implements it |
| `ClientExceptionInterface` (extends `\Throwable`, here `std::error::Error`) | `ClientExceptionInterface.php` | `tests/main.rs` |
| `NetworkExceptionInterface`: `getRequest()`, no response | `NetworkExceptionInterface.php` | `tests/main.rs` |
| `RequestExceptionInterface`: `getRequest()` | `RequestExceptionInterface.php` | `tests/main.rs` |
| The interface names, for implementations' `instanceof` | all | Constants only |

The package has no PHPUnit tests upstream (`parity/psr/http-client.tsv`
is empty).

Rust shape:

- `ClientInterface<R>` is generic over the request type; the default
  `dyn RequestInterface` accepts every request, as in PHP. The response
  and the error are associated types (psr-http-message responses are
  concrete types, as their `with*()` methods return `Self`).
- `ClientExceptionInterface::as_request_exception()` and
  `as_network_exception()` are the `instanceof` checks for the narrower
  interfaces.
- `getRequest()` borrows the request as `&dyn RequestInterface`.

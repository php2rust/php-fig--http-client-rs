# PSR-18 HTTP client interfaces

Private workspace crate: a port of `psr/http-client` 1.0.3 (`bb5906ed`),
the version symfony/http-client's Psr18Client tests install. MIT;
psr/http-client copyright PHP Framework Interoperability Group. Unofficial.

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

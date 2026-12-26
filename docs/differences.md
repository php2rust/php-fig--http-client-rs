# Differences from PHP

This is the list of the known differences between `php2rs-php-fig-http-client` and `psr/http-client` 1.0.3.
Each one has its reason, and the test that fixes the behaviour of the port.
"Types" in the last column means that the compiler enforces it.

Review: the list was made from the source, the notes and the tests of the port on
2026-12-26. It waits for the approval of the owner.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | `sendRequest()` accepts each `RequestInterface` object and returns some `ResponseInterface` object. | `ClientInterface<R>` has the request type as a parameter; the default is `dyn RequestInterface`, which accepts each request. The response and the error are one type for each client. | The `with*()` methods of a message return its own type. | `main.rs::a_client_works_through_a_trait_object` |
| 2 | `instanceof` finds a request or a network exception. | `as_request_exception()` and `as_network_exception()` do this. | Rust has no `instanceof` for traits. | `main.rs::a_network_error_is_a_network_exception_with_the_request`, `main.rs::an_invalid_request_is_a_request_exception_with_the_request` |

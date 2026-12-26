//! The one test binary: an in-memory PSR-7 implementation (taken from
//! psr-http-message's own tests) and a client written against the PSR-18
//! traits, to check that the interfaces can be implemented and used as
//! PSR-18 describes. The package has no PHPUnit tests upstream.
//!
//! Upstream: none

#![expect(
    clippy::disallowed_types,
    reason = "streams, URIs and uploaded files are shared PHP objects"
)]
#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a poisoned lock or an oversized buffer is a test bug"
)]
#![expect(
    clippy::significant_drop_tightening,
    reason = "test streams hold their lock for the whole call, as a PHP call runs to its end"
)]

use std::sync::{Arc, Mutex, MutexGuard};
use std::{error, fmt};

use php2rs_compatibility_tools::value::stream::Resource;
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpString, Thrown, Value};
use php2rs_php_fig_http_client::{
    ClientExceptionInterface, ClientInterface, NetworkExceptionInterface, RequestExceptionInterface,
};
use psr_http_message::{
    HeaderValue, Headers, MessageInterface, RequestInterface, ResponseInterface, Stream,
    StreamInterface, Uri, UriInterface, Whence,
};

fn invalid(message: &str) -> Thrown {
    Thrown::new("InvalidArgumentException", message, 0)
}

fn runtime(message: &str) -> Thrown {
    Thrown::new("RuntimeException", message, 0)
}

// --- Stream ----------------------------------------------------------------

#[derive(Default)]
struct Buffer {
    bytes: Vec<u8>,
    position: usize,
    closed: bool,
}

#[derive(Default)]
struct MemoryStream(Mutex<Buffer>);

impl MemoryStream {
    fn shared(bytes: &[u8]) -> Stream {
        Arc::new(Self(Mutex::new(Buffer {
            bytes: bytes.to_vec(),
            ..Buffer::default()
        })))
    }

    fn buffer(&self) -> MutexGuard<'_, Buffer> {
        self.0.lock().unwrap()
    }
}

impl StreamInterface for MemoryStream {
    fn to_php_string(&self) -> Result<PhpString, Thrown> {
        let mut buffer = self.buffer();
        if buffer.closed {
            return Err(runtime("Stream is detached"));
        }
        buffer.position = buffer.bytes.len();
        Ok(PhpString::from(buffer.bytes.clone()))
    }

    fn close(&self) -> Result<(), Thrown> {
        self.buffer().closed = true;
        Ok(())
    }

    fn detach(&self) -> Option<Resource> {
        self.buffer().closed = true;
        None
    }

    fn get_size(&self) -> Result<Option<i64>, Thrown> {
        let buffer = self.buffer();
        Ok((!buffer.closed).then(|| i64::try_from(buffer.bytes.len()).unwrap()))
    }

    fn tell(&self) -> Result<i64, Thrown> {
        let buffer = self.buffer();
        if buffer.closed {
            return Err(runtime("Stream is detached"));
        }
        Ok(i64::try_from(buffer.position).unwrap())
    }

    fn eof(&self) -> bool {
        let buffer = self.buffer();
        buffer.closed || buffer.position >= buffer.bytes.len()
    }

    fn is_seekable(&self) -> bool {
        !self.buffer().closed
    }

    fn seek(&self, offset: i64, whence: Whence) -> Result<(), Thrown> {
        let mut buffer = self.buffer();
        let base = match whence {
            Whence::Set => 0,
            Whence::Cur => i64::try_from(buffer.position).unwrap(),
            Whence::End => i64::try_from(buffer.bytes.len()).unwrap(),
        };
        let target = usize::try_from(base + offset)
            .map_err(|_| runtime("Unable to seek to stream position"))?;
        buffer.position = target;
        Ok(())
    }

    fn is_writable(&self) -> bool {
        !self.buffer().closed
    }

    fn write(&self, string: &[u8]) -> Result<i64, Thrown> {
        let mut buffer = self.buffer();
        if buffer.closed {
            return Err(runtime("Cannot write to a non-writable stream"));
        }
        let start = buffer.position;
        let end = start + string.len();
        if buffer.bytes.len() < end {
            buffer.bytes.resize(end, 0);
        }
        buffer.bytes[start..end].copy_from_slice(string);
        buffer.position = end;
        Ok(i64::try_from(string.len()).unwrap())
    }

    fn is_readable(&self) -> bool {
        !self.buffer().closed
    }

    fn read(&self, length: i64) -> Result<PhpString, Thrown> {
        let mut buffer = self.buffer();
        if buffer.closed {
            return Err(runtime("Cannot read from non-readable stream"));
        }
        let length =
            usize::try_from(length).map_err(|_| runtime("Length parameter cannot be negative"))?;
        let start = buffer.position.min(buffer.bytes.len());
        let end = (start + length).min(buffer.bytes.len());
        buffer.position = end;
        Ok(PhpString::from(&buffer.bytes[start..end]))
    }

    fn get_contents(&self) -> Result<PhpString, Thrown> {
        self.read(i64::MAX / 2)
    }

    fn get_metadata(&self, key: Option<&[u8]>) -> Value {
        let mut meta = PhpArray::new();
        meta.insert(Key::Str("seekable".into()), Value::Bool(self.is_seekable()));
        match key {
            None => Value::Array(meta),
            Some(key) => meta.get(&Key::Str(key.into())).cloned().unwrap_or_default(),
        }
    }
}

// --- Uri -------------------------------------------------------------------

#[derive(Clone, Default)]
struct SimpleUri {
    scheme: Vec<u8>,
    user_info: Vec<u8>,
    host: Vec<u8>,
    port: Option<i64>,
    path: Vec<u8>,
    query: Vec<u8>,
    fragment: Vec<u8>,
}

impl SimpleUri {
    const fn standard_port(&self) -> Option<i64> {
        match self.scheme.as_slice() {
            b"http" => Some(80),
            b"https" => Some(443),
            _ => None,
        }
    }

    fn shared(self) -> Uri {
        Arc::new(self)
    }
}

impl UriInterface for SimpleUri {
    fn get_scheme(&self) -> PhpString {
        self.scheme.clone().into()
    }

    fn get_authority(&self) -> PhpString {
        let mut authority = Vec::new();
        if !self.user_info.is_empty() {
            authority.extend_from_slice(&self.user_info);
            authority.push(b'@');
        }
        authority.extend_from_slice(&self.host);
        if let Some(port) = self.get_port() {
            authority.extend_from_slice(format!(":{port}").as_bytes());
        }
        authority.into()
    }

    fn get_user_info(&self) -> PhpString {
        self.user_info.clone().into()
    }

    fn get_host(&self) -> PhpString {
        self.host.clone().into()
    }

    fn get_port(&self) -> Option<i64> {
        self.port.filter(|port| Some(*port) != self.standard_port())
    }

    fn get_path(&self) -> PhpString {
        self.path.clone().into()
    }

    fn get_query(&self) -> PhpString {
        self.query.clone().into()
    }

    fn get_fragment(&self) -> PhpString {
        self.fragment.clone().into()
    }

    fn with_scheme(&self, scheme: &[u8]) -> Result<Uri, Thrown> {
        Ok(Self {
            scheme: scheme.to_ascii_lowercase(),
            ..self.clone()
        }
        .shared())
    }

    fn with_user_info(&self, user: &[u8], password: Option<&[u8]>) -> Result<Uri, Thrown> {
        let mut user_info = user.to_vec();
        if let Some(password) = password.filter(|p| !p.is_empty() && !user.is_empty()) {
            user_info.push(b':');
            user_info.extend_from_slice(password);
        }
        Ok(Self {
            user_info,
            ..self.clone()
        }
        .shared())
    }

    fn with_host(&self, host: &[u8]) -> Result<Uri, Thrown> {
        Ok(Self {
            host: host.to_ascii_lowercase(),
            ..self.clone()
        }
        .shared())
    }

    fn with_port(&self, port: Option<i64>) -> Result<Uri, Thrown> {
        if port.is_some_and(|port| !(0..=65535).contains(&port)) {
            return Err(invalid("Invalid port: must be between 0 and 65535"));
        }
        Ok(Self {
            port,
            ..self.clone()
        }
        .shared())
    }

    fn with_path(&self, path: &[u8]) -> Result<Uri, Thrown> {
        Ok(Self {
            path: path.to_vec(),
            ..self.clone()
        }
        .shared())
    }

    fn with_query(&self, query: &[u8]) -> Result<Uri, Thrown> {
        Ok(Self {
            query: query.to_vec(),
            ..self.clone()
        }
        .shared())
    }

    fn with_fragment(&self, fragment: &[u8]) -> Uri {
        Self {
            fragment: fragment.to_vec(),
            ..self.clone()
        }
        .shared()
    }

    fn to_php_string(&self) -> PhpString {
        let mut uri = Vec::new();
        if !self.scheme.is_empty() {
            uri.extend_from_slice(&self.scheme);
            uri.push(b':');
        }
        let authority = self.get_authority();
        if !authority.is_empty() {
            uri.extend_from_slice(b"//");
            uri.extend_from_slice(&authority);
        }
        uri.extend_from_slice(&self.path);
        if !self.query.is_empty() {
            uri.push(b'?');
            uri.extend_from_slice(&self.query);
        }
        if !self.fragment.is_empty() {
            uri.push(b'#');
            uri.extend_from_slice(&self.fragment);
        }
        uri.into()
    }
}

// --- Messages --------------------------------------------------------------

/// What every message holds.
#[derive(Clone)]
struct Message {
    version: PhpString,
    headers: Headers,
    body: Stream,
}

impl Message {
    fn new() -> Self {
        Self {
            version: "1.1".into(),
            headers: Vec::new(),
            body: MemoryStream::shared(b""),
        }
    }

    fn find(&self, name: &[u8]) -> Option<usize> {
        self.headers
            .iter()
            .position(|(n, _)| n.eq_ignore_ascii_case(name))
    }

    fn validate(name: &[u8], values: &[PhpString]) -> Result<(), Thrown> {
        if name.is_empty() || !name.iter().all(|b| b.is_ascii_graphic() && *b != b':') {
            return Err(invalid(
                "Header name must be an RFC 7230 compatible string.",
            ));
        }
        if values.is_empty()
            || values
                .iter()
                .any(|v| v.contains(&b'\n') || v.contains(&b'\r'))
        {
            return Err(invalid("Header value must be RFC 7230 compatible."));
        }
        Ok(())
    }

    fn with_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
        let values = value.into_values();
        Self::validate(name, &values)?;
        let mut copy = self.clone();
        copy.headers.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
        copy.headers.push((name.into(), values));
        Ok(copy)
    }

    fn with_added_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
        let values = value.into_values();
        Self::validate(name, &values)?;
        let mut copy = self.clone();
        match copy.find(name) {
            Some(i) => copy.headers[i].1.extend(values),
            None => copy.headers.push((name.into(), values)),
        }
        Ok(copy)
    }

    fn without_header(&self, name: &[u8]) -> Self {
        let mut copy = self.clone();
        copy.headers.retain(|(n, _)| !n.eq_ignore_ascii_case(name));
        copy
    }

    fn header(&self, name: &[u8]) -> Vec<PhpString> {
        self.find(name)
            .map_or_else(Vec::new, |i| self.headers[i].1.clone())
    }
}

/// Implements `MessageInterface` for a type with a `message: Message`
/// field.
macro_rules! message {
    ($type:ty) => {
        impl MessageInterface for $type {
            fn get_protocol_version(&self) -> PhpString {
                self.message.version.clone()
            }

            fn with_protocol_version(&self, version: &[u8]) -> Result<Self, Thrown> {
                let mut copy = self.clone();
                copy.message.version = version.into();
                Ok(copy)
            }

            fn get_headers(&self) -> Headers {
                self.message.headers.clone()
            }

            fn has_header(&self, name: &[u8]) -> bool {
                self.message.find(name).is_some()
            }

            fn get_header(&self, name: &[u8]) -> Vec<PhpString> {
                self.message.header(name)
            }

            fn get_header_line(&self, name: &[u8]) -> PhpString {
                self.message
                    .header(name)
                    .iter()
                    .map(|v| v.as_bytes())
                    .collect::<Vec<_>>()
                    .join(&b","[..])
                    .into()
            }

            fn with_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
                Ok(Self {
                    message: self.message.with_header(name, value)?,
                    ..self.clone()
                })
            }

            fn with_added_header(&self, name: &[u8], value: HeaderValue) -> Result<Self, Thrown> {
                Ok(Self {
                    message: self.message.with_added_header(name, value)?,
                    ..self.clone()
                })
            }

            fn without_header(&self, name: &[u8]) -> Self {
                Self {
                    message: self.message.without_header(name),
                    ..self.clone()
                }
            }

            fn get_body(&self) -> Stream {
                Arc::clone(&self.message.body)
            }

            fn with_body(&self, body: Stream) -> Result<Self, Thrown> {
                let mut copy = self.clone();
                copy.message.body = body;
                Ok(copy)
            }
        }
    };
}

#[derive(Clone)]
struct Request {
    message: Message,
    method: PhpString,
    uri: Uri,
    target: Option<PhpString>,
}

impl Request {
    fn new(method: &str, uri: Uri) -> Self {
        Self {
            message: Message::new(),
            method: method.into(),
            uri,
            target: None,
        }
        .with_uri_host(false)
    }

    fn with_uri_host(mut self, preserve_host: bool) -> Self {
        let host = self.uri.get_host();
        if host.is_empty() || (preserve_host && !self.get_header_line(b"Host").is_empty()) {
            return self;
        }
        let mut value = host.to_vec();
        if let Some(port) = self.uri.get_port() {
            value.extend_from_slice(format!(":{port}").as_bytes());
        }
        // Host goes first, as RFC 7230 section 5.4 asks.
        self.message
            .headers
            .retain(|(n, _)| !n.eq_ignore_ascii_case(b"Host"));
        self.message
            .headers
            .insert(0, ("Host".into(), vec![value.into()]));
        self
    }
}

message!(Request);

impl RequestInterface for Request {
    fn get_request_target(&self) -> PhpString {
        if let Some(target) = &self.target {
            return target.clone();
        }
        let mut target = self.uri.get_path().to_vec();
        if target.is_empty() {
            target.push(b'/');
        }
        let query = self.uri.get_query();
        if !query.is_empty() {
            target.push(b'?');
            target.extend_from_slice(&query);
        }
        target.into()
    }

    fn with_request_target(&self, request_target: &[u8]) -> Result<Self, Thrown> {
        Ok(Self {
            target: Some(request_target.into()),
            ..self.clone()
        })
    }

    fn get_method(&self) -> PhpString {
        self.method.clone()
    }

    fn with_method(&self, method: &[u8]) -> Result<Self, Thrown> {
        if method.is_empty() {
            return Err(invalid("Method must be a non-empty string."));
        }
        Ok(Self {
            method: method.into(),
            ..self.clone()
        })
    }

    fn get_uri(&self) -> Uri {
        Arc::clone(&self.uri)
    }

    fn with_uri(&self, uri: Uri, preserve_host: bool) -> Result<Self, Thrown> {
        Ok(Self {
            uri,
            ..self.clone()
        }
        .with_uri_host(preserve_host))
    }
}

#[derive(Clone)]
struct Response {
    message: Message,
    status: i64,
    reason: PhpString,
}

message!(Response);

impl ResponseInterface for Response {
    fn get_status_code(&self) -> i64 {
        self.status
    }

    fn with_status(&self, code: i64, reason_phrase: &[u8]) -> Result<Self, Thrown> {
        if !(100..600).contains(&code) {
            return Err(invalid(
                "Status code must be an integer value between 1xx and 5xx.",
            ));
        }
        let reason = match (reason_phrase, code) {
            (b"", 404) => "Not Found".into(),
            (b"", 200) => "OK".into(),
            (phrase, _) => phrase.into(),
        };
        Ok(Self {
            status: code,
            reason,
            ..self.clone()
        })
    }

    fn get_reason_phrase(&self) -> PhpString {
        self.reason.clone()
    }
}

// --- Client ----------------------------------------------------------------

/// What the test client throws.
#[derive(Debug)]
enum ClientError {
    /// A `NetworkExceptionInterface`, with the request.
    Network(Request, String),
    /// A `RequestExceptionInterface`, with the request.
    Request(Request, String),
}

impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Request")
            .field("method", &self.method)
            .field("uri", &self.uri.to_php_string())
            .finish_non_exhaustive()
    }
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Network(_, message) | Self::Request(_, message) => f.write_str(message),
        }
    }
}

impl error::Error for ClientError {}

impl ClientExceptionInterface for ClientError {
    fn as_request_exception(&self) -> Option<&dyn RequestExceptionInterface> {
        matches!(self, Self::Request(..)).then_some(self as &dyn RequestExceptionInterface)
    }

    fn as_network_exception(&self) -> Option<&dyn NetworkExceptionInterface> {
        matches!(self, Self::Network(..)).then_some(self as &dyn NetworkExceptionInterface)
    }
}

impl RequestExceptionInterface for ClientError {
    fn get_request(&self) -> &dyn RequestInterface {
        match self {
            Self::Network(request, _) | Self::Request(request, _) => request,
        }
    }
}

impl NetworkExceptionInterface for ClientError {
    fn get_request(&self) -> &dyn RequestInterface {
        RequestExceptionInterface::get_request(self)
    }
}

/// A client with canned answers: a host named `unreachable` fails as a
/// network error, an empty method as a request error, the path `/404`
/// gives a 404 response and every other request a 200 response that
/// echoes the method and the body.
struct Client;

impl ClientInterface for Client {
    type Response = Response;
    type Error = ClientError;

    fn send_request(&self, request: &dyn RequestInterface) -> Result<Response, ClientError> {
        let copy = Request::new(
            &String::from_utf8_lossy(&request.get_method()),
            request.get_uri(),
        );
        if request.get_uri().get_host().as_ref() == b"unreachable" {
            return Err(ClientError::Network(
                copy,
                "Could not resolve host: unreachable".into(),
            ));
        }
        if request.get_method().is_empty() {
            return Err(ClientError::Request(copy, "The method is missing".into()));
        }
        let (status, reason) = if request.get_uri().get_path().as_ref() == b"/404" {
            (404, "Not Found")
        } else {
            (200, "OK")
        };
        let mut echo = request.get_method().to_vec();
        echo.push(b' ');
        echo.extend_from_slice(&request.get_body().to_php_string().unwrap());
        Ok(Response {
            message: Message {
                body: MemoryStream::shared(&echo),
                ..Message::new()
            },
            status,
            reason: reason.into(),
        })
    }
}

fn request(method: &str, uri: &str) -> Request {
    let (scheme, rest) = uri.split_once("://").unwrap();
    let (host, path) = rest.find('/').map_or((rest, ""), |i| rest.split_at(i));
    Request::new(
        method,
        SimpleUri {
            scheme: scheme.into(),
            host: host.into(),
            path: path.into(),
            ..SimpleUri::default()
        }
        .shared(),
    )
}

// --- Tests -----------------------------------------------------------------

#[test]
fn send_request_returns_the_response() {
    let request = request("POST", "http://example.com/a")
        .with_body(MemoryStream::shared(b"body"))
        .unwrap();
    let response = Client.send_request(&request).unwrap();
    assert_eq!(
        (
            response.get_status_code(),
            response.get_body().to_php_string().unwrap()
        ),
        (200, PhpString::from("POST body"))
    );
}

#[test]
fn an_error_status_is_a_response_not_an_exception() {
    let response = Client
        .send_request(&request("GET", "http://example.com/404"))
        .unwrap();
    assert_eq!(
        (response.get_status_code(), response.get_reason_phrase()),
        (404, "Not Found".into())
    );
}

#[test]
fn a_network_error_is_a_network_exception_with_the_request() {
    let error = Client
        .send_request(&request("GET", "http://unreachable/"))
        .err()
        .unwrap();
    let network = error.as_network_exception().unwrap();
    assert_eq!(
        (
            error.to_string(),
            error.as_request_exception().is_none(),
            network.get_request().get_uri().to_php_string(),
        ),
        (
            "Could not resolve host: unreachable".to_owned(),
            true,
            PhpString::from("http://unreachable/"),
        )
    );
}

#[test]
fn an_invalid_request_is_a_request_exception_with_the_request() {
    let error = Client
        .send_request(&request("", "http://example.com/"))
        .err()
        .unwrap();
    let failed = error.as_request_exception().unwrap();
    assert_eq!(
        (
            error.as_network_exception().is_none(),
            failed.get_request().get_uri().get_host(),
        ),
        (true, PhpString::from("example.com"))
    );
}

#[test]
fn a_client_works_through_a_trait_object() {
    let client: &dyn ClientInterface<Response = Response, Error = ClientError> = &Client;
    let response = client
        .send_request(&request("GET", "http://example.com/"))
        .unwrap();
    assert_eq!(response.get_status_code(), 200);
}

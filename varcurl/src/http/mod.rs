//! Synchronous and asynchronous HTTP clients for Variational Omni's REST `/v1` and legacy
//! `/metadata/v2/stats` APIs built on [`tidecurl_transport`] and [`varcurl_proto`].

use core::fmt;
use std::sync::Arc;
#[cfg(feature = "serde")]
use std::time::{SystemTime, UNIX_EPOCH};

pub use tidecurl_transport::FailedResponse;
#[cfg(any(feature = "ureq", feature = "reqwest"))]
use tidecurl_transport::HttpClientOptions;
#[cfg(feature = "reqwest")]
use tidecurl_transport::ReqwestTransport;
#[cfg(feature = "ureq")]
use tidecurl_transport::UreqTransport;
#[cfg(feature = "serde")]
use tidecurl_transport::http_types::Response;
use tidecurl_transport::{
  AsyncHttpTransport, HttpOptionsError, RawHttpRequest, RawHttpResponse, SyncHttpTransport,
  http_types::HeaderMap,
};
use varcurl_proto::{
  ClockOffsetTracker, DecodeError, EncodeError, EncodedRequest, EndpointConfigError,
  EndpointOptions, Endpoints, Environment, PublicKeyHex, RateLimitHeaders, RequestSigner,
  SigningError, X_VARIATIONAL_SIGNATURE_HEADER,
};
#[cfg(feature = "serde")]
use varcurl_proto::{DefaultJsonCodec, HttpOperation, JsonCodec};
use vitrina::View;

/// Error returned by [`SyncHttpClient`] and [`AsyncHttpClient`].
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum HttpClientError<E> {
  /// Variational Omni endpoint configuration validation failed.
  #[error("invalid Variational Omni endpoint configuration: {0}")]
  EndpointConfig(#[from] EndpointConfigError),

  /// HTTP transport option or header validation failed.
  #[error("invalid HTTP client options or header: {0}")]
  Options(#[from] HttpOptionsError),

  /// Encoding the Variational Omni HTTP operation failed before any network I/O.
  #[error("failed to encode Variational Omni HTTP request: {0}")]
  Encode(#[from] EncodeError),

  /// Signing the Variational Omni HTTP request failed before any network I/O.
  #[error("failed to sign Variational Omni HTTP request: {0}")]
  Signing(#[from] SigningError),

  /// An authenticated `/v1/*` operation was executed without a configured [`RequestSigner`].
  #[error("authenticated Variational Omni request requires a configured RequestSigner")]
  MissingSigner,

  /// The backing HTTP transport failed (DNS, TCP, TLS, timeout, or I/O error).
  #[error("HTTP transport failed: {0}")]
  Transport(#[source] E),

  /// Decoding the HTTP response status or body failed.
  ///
  /// Preserves both the [`DecodeError`] and the full [`RawHttpResponse`] (status, version,
  /// headers, and raw body) inside [`FailedResponse`].
  #[error("failed to decode Variational Omni HTTP response: {0}")]
  Decode(#[from] FailedResponse<DecodeError>),
}

/// Converts a protocol-layer [`EncodedRequest`] into a wire-ready [`RawHttpRequest`] targeting
/// `endpoints`.
///
/// Resolves the target host (`OmniApi` for `/v1/*` routes or `LegacyStats` for
/// `/metadata/v2/stats`), preserves the exact serialized body bytes, and marks any
/// `x-variational-signature` header as sensitive so it is redacted in `Debug` output.
pub fn build_raw_request(
  endpoints: &Endpoints,
  request: EncodedRequest,
) -> Result<RawHttpRequest, HttpOptionsError> {
  let method = request.method();
  let url = endpoints.resolve_url(request.host(), request.path_and_query());
  let headers = request.headers();
  let body = request.body().clone();

  let mut raw = RawHttpRequest::new(method, url.as_str()).with_body(body);
  for (name, value) in headers {
    if name.eq_ignore_ascii_case(X_VARIATIONAL_SIGNATURE_HEADER) {
      raw = raw.try_with_sensitive_header(name, value.as_str())?;
    } else {
      raw = raw.try_with_header(name, value.as_str())?;
    }
  }
  Ok(raw)
}

/// Parses Variational Omni rate-limit and correlation headers (`x-ratelimit-*`, `retry-after`, and
/// `x-request-id`) from an HTTP [`HeaderMap`].
///
/// Accepts headers from either a successful
/// [`Response::headers`](tidecurl_transport::http_types::Response::headers) or a failed
/// [`RawHttpResponse::headers`].
pub fn parse_rate_limit_headers(headers: &HeaderMap) -> RateLimitHeaders {
  RateLimitHeaders::parse(
    headers
      .iter()
      .filter_map(|(name, value)| value.to_str().ok().map(|val| (name.as_str(), val))),
  )
}

#[cfg(feature = "serde")]
fn system_time_ms() -> Result<i64, SigningError> {
  let elapsed = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map_err(|_| SigningError::NegativeTimestamp)?;
  i64::try_from(elapsed.as_millis()).map_err(|_| SigningError::NegativeTimestamp)
}

#[cfg(feature = "serde")]
fn current_timestamp_ms(clock: ClockOffsetTracker) -> Result<i64, SigningError> {
  let local_now_ms = system_time_ms()?;
  let adjusted = clock.adjusted_timestamp_ms(local_now_ms);
  if adjusted < 0 {
    return Err(SigningError::NegativeTimestamp);
  }
  Ok(adjusted)
}

#[cfg(feature = "serde")]
fn sign_with_client_signer<E>(
  encoded: &mut EncodedRequest,
  endpoints: &Endpoints,
  clock: ClockOffsetTracker,
  signer: Option<&(dyn RequestSigner + Send + Sync)>,
) -> Result<(), HttpClientError<E>> {
  if !encoded.requires_auth() {
    return Ok(());
  }
  let Some(signer) = signer else {
    return Err(HttpClientError::MissingSigner);
  };
  let timestamp_ms = current_timestamp_ms(clock)?;
  let ctx = encoded.signing_context(endpoints.environment(), timestamp_ms);
  let headers = signer.sign_request(&ctx)?;
  encoded.set_signed_headers(headers);
  Ok(())
}

/// Synchronous Variational Omni HTTP client backed by any [`SyncHttpTransport`].
#[derive(Clone)]
pub struct SyncHttpClient<T> {
  endpoints: Endpoints,
  signer: Option<Arc<dyn RequestSigner + Send + Sync>>,
  clock: ClockOffsetTracker,
  transport: T,
}

impl<T: fmt::Debug> fmt::Debug for SyncHttpClient<T> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("SyncHttpClient")
      .field("endpoints", &self.endpoints)
      .field("signer_public_key", &self.signer_public_key())
      .field("clock", &self.clock)
      .field("transport", &self.transport)
      .finish()
  }
}

impl<T> SyncHttpClient<T> {
  /// Constructs a client targeting validated `endpoints` using `transport`.
  #[inline]
  pub const fn new(endpoints: Endpoints, transport: T) -> Self {
    Self {
      endpoints,
      signer: None,
      clock: ClockOffsetTracker::new(),
      transport,
    }
  }

  /// Constructs a client targeting the canonical URLs of `environment` using `transport`.
  #[inline]
  pub fn official(environment: Environment, transport: T) -> Self {
    Self::new(Endpoints::for_environment(environment), transport)
  }

  /// Validates `options` and constructs a client using `transport`.
  #[inline]
  pub fn from_endpoint_options(
    options: &EndpointOptions,
    transport: T,
  ) -> Result<Self, EndpointConfigError> {
    Ok(Self::new(options.resolve()?, transport))
  }

  /// Attaches a [`RequestSigner`] used automatically for authenticated `/v1/*` operations.
  #[must_use]
  #[inline]
  pub fn with_signer<S: RequestSigner + Send + Sync + 'static>(mut self, signer: S) -> Self {
    self.signer = Some(Arc::new(signer));
    self
  }

  /// Attaches a shared [`RequestSigner`] used automatically for authenticated `/v1/*` operations.
  #[must_use]
  #[inline]
  pub fn with_shared_signer(mut self, signer: Arc<dyn RequestSigner + Send + Sync>) -> Self {
    self.signer = Some(signer);
    self
  }

  /// Clears any configured [`RequestSigner`].
  #[must_use]
  #[inline]
  pub fn without_signer(mut self) -> Self {
    self.signer = None;
    self
  }

  /// Seeds the client's [`ClockOffsetTracker`] with an initial signed offset in milliseconds
  /// (`server_time_ms - local_time_ms`).
  #[must_use]
  #[inline]
  pub const fn with_clock_offset_ms(mut self, offset_ms: i64) -> Self {
    self.clock = ClockOffsetTracker::with_offset_ms(offset_ms);
    self
  }

  /// Returns the validated Variational Omni [`Endpoints`].
  #[inline]
  pub const fn endpoints(&self) -> &Endpoints {
    &self.endpoints
  }

  /// Returns the configured signer's [`PublicKeyHex`], if a signer is attached.
  #[inline]
  pub fn signer_public_key(&self) -> Option<&PublicKeyHex> {
    self.signer.as_deref().map(|s| s.public_key())
  }

  /// Returns the current [`ClockOffsetTracker`].
  #[inline]
  pub const fn clock(&self) -> ClockOffsetTracker {
    self.clock
  }

  /// Returns a mutable reference to the client's [`ClockOffsetTracker`].
  #[inline]
  pub const fn clock_mut(&mut self) -> &mut ClockOffsetTracker {
    &mut self.clock
  }

  /// Returns a shared reference to the backing transport.
  #[inline]
  pub const fn transport(&self) -> &T {
    &self.transport
  }

  /// Returns a mutable reference to the backing transport.
  #[inline]
  pub const fn transport_mut(&mut self) -> &mut T {
    &mut self.transport
  }

  /// Consumes this client and returns the backing transport.
  #[inline]
  pub fn into_transport(self) -> T {
    self.transport
  }
}

impl<T: SyncHttpTransport> SyncHttpClient<T> {
  /// Dispatches an already-encoded [`EncodedRequest`] synchronously and returns the raw response.
  pub fn send_encoded(
    &self,
    request: EncodedRequest,
  ) -> Result<RawHttpResponse, HttpClientError<T::Error>> {
    let raw = build_raw_request(&self.endpoints, request)?;
    self.transport.send(raw).map_err(HttpClientError::Transport)
  }

  /// Encodes, signs (when required by the operation's `AuthScope`), transmits, and decodes a typed
  /// [`HttpOperation`] using the default JSON codec and configured signer.
  ///
  /// Returns an HTTP [`Response`] wrapping `Op::Response` (preserving status, version, and
  /// headers; call [`Response::into_body`] for the decoded value). Decode failures return
  /// [`HttpClientError::Decode`] carrying [`FailedResponse`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub fn execute<Op: HttpOperation>(
    &self,
    operation: &Op,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    let codec = DefaultJsonCodec::default();
    self.execute_with_codec(operation, &codec)
  }

  /// Encodes, signs (when required by the operation's `AuthScope`), transmits, and decodes a typed
  /// [`HttpOperation`] using a custom [`JsonCodec`] and configured signer.
  ///
  /// Returns an HTTP [`Response`] wrapping `Op::Response` (preserving status, version, and
  /// headers; call [`Response::into_body`] for the decoded value). Decode failures return
  /// [`HttpClientError::Decode`] carrying [`FailedResponse`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub fn execute_with_codec<Op: HttpOperation, C: JsonCodec>(
    &self,
    operation: &Op,
    codec: &C,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    let mut encoded = operation.encode(codec)?;
    sign_with_client_signer(
      &mut encoded,
      &self.endpoints,
      self.clock,
      self.signer.as_deref(),
    )?;
    let response = self.send_encoded(encoded)?;
    Ok(response.decode_with(|raw| operation.decode(codec, raw.status_code(), raw.body()))?)
  }

  /// Encodes, signs with a per-call [`RequestSigner`] using the client's adjusted clock,
  /// transmits, and decodes a typed [`HttpOperation`] using the default JSON codec.
  ///
  /// Returns an HTTP [`Response`] wrapping `Op::Response` (preserving status, version, and
  /// headers; call [`Response::into_body`] for the decoded value). Decode failures return
  /// [`HttpClientError::Decode`] carrying [`FailedResponse`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub fn execute_signed<Op: HttpOperation, S: RequestSigner>(
    &self,
    operation: &Op,
    signer: &S,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    let codec = DefaultJsonCodec::default();
    let mut encoded = operation.encode(&codec)?;
    if encoded.requires_auth() {
      let timestamp_ms = current_timestamp_ms(self.clock)?;
      encoded.sign_with(self.endpoints.environment(), timestamp_ms, signer)?;
    }
    let response = self.send_encoded(encoded)?;
    Ok(response.decode_with(|raw| operation.decode(&codec, raw.status_code(), raw.body()))?)
  }

  /// Encodes, signs with a per-call [`RequestSigner`] at an explicit Unix millisecond timestamp,
  /// transmits, and decodes a typed [`HttpOperation`] using the default JSON codec.
  ///
  /// Returns an HTTP [`Response`] wrapping `Op::Response` (preserving status, version, and
  /// headers; call [`Response::into_body`] for the decoded value). Decode failures return
  /// [`HttpClientError::Decode`] carrying [`FailedResponse`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub fn execute_signed_at<Op: HttpOperation, S: RequestSigner>(
    &self,
    operation: &Op,
    timestamp_ms: i64,
    signer: &S,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    let codec = DefaultJsonCodec::default();
    self.execute_signed_with_codec(operation, &codec, timestamp_ms, signer)
  }

  /// Encodes, signs with a per-call [`RequestSigner`] at an explicit Unix millisecond timestamp,
  /// transmits, and decodes a typed [`HttpOperation`] using a custom [`JsonCodec`].
  ///
  /// Returns an HTTP [`Response`] wrapping `Op::Response` (preserving status, version, and
  /// headers; call [`Response::into_body`] for the decoded value). Decode failures return
  /// [`HttpClientError::Decode`] carrying [`FailedResponse`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub fn execute_signed_with_codec<Op: HttpOperation, C: JsonCodec, S: RequestSigner>(
    &self,
    operation: &Op,
    codec: &C,
    timestamp_ms: i64,
    signer: &S,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    let mut encoded = operation.encode(codec)?;
    encoded.sign_with(self.endpoints.environment(), timestamp_ms, signer)?;
    let response = self.send_encoded(encoded)?;
    Ok(response.decode_with(|raw| operation.decode(codec, raw.status_code(), raw.body()))?)
  }
}

/// Asynchronous Variational Omni HTTP client backed by any [`AsyncHttpTransport`].
#[derive(Clone)]
pub struct AsyncHttpClient<T> {
  endpoints: Endpoints,
  signer: Option<Arc<dyn RequestSigner + Send + Sync>>,
  clock: ClockOffsetTracker,
  transport: T,
}

impl<T: fmt::Debug> fmt::Debug for AsyncHttpClient<T> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("AsyncHttpClient")
      .field("endpoints", &self.endpoints)
      .field("signer_public_key", &self.signer_public_key())
      .field("clock", &self.clock)
      .field("transport", &self.transport)
      .finish()
  }
}

impl<T> AsyncHttpClient<T> {
  /// Constructs an async client targeting validated `endpoints` using `transport`.
  #[inline]
  pub const fn new(endpoints: Endpoints, transport: T) -> Self {
    Self {
      endpoints,
      signer: None,
      clock: ClockOffsetTracker::new(),
      transport,
    }
  }

  /// Constructs an async client targeting the canonical URLs of `environment` using `transport`.
  #[inline]
  pub fn official(environment: Environment, transport: T) -> Self {
    Self::new(Endpoints::for_environment(environment), transport)
  }

  /// Validates `options` and constructs an async client using `transport`.
  #[inline]
  pub fn from_endpoint_options(
    options: &EndpointOptions,
    transport: T,
  ) -> Result<Self, EndpointConfigError> {
    Ok(Self::new(options.resolve()?, transport))
  }

  /// Attaches a [`RequestSigner`] used automatically for authenticated `/v1/*` operations.
  #[must_use]
  #[inline]
  pub fn with_signer<S: RequestSigner + Send + Sync + 'static>(mut self, signer: S) -> Self {
    self.signer = Some(Arc::new(signer));
    self
  }

  /// Attaches a shared [`RequestSigner`] used automatically for authenticated `/v1/*` operations.
  #[must_use]
  #[inline]
  pub fn with_shared_signer(mut self, signer: Arc<dyn RequestSigner + Send + Sync>) -> Self {
    self.signer = Some(signer);
    self
  }

  /// Clears any configured [`RequestSigner`].
  #[must_use]
  #[inline]
  pub fn without_signer(mut self) -> Self {
    self.signer = None;
    self
  }

  /// Seeds the client's [`ClockOffsetTracker`] with an initial signed offset in milliseconds
  /// (`server_time_ms - local_time_ms`).
  #[must_use]
  #[inline]
  pub const fn with_clock_offset_ms(mut self, offset_ms: i64) -> Self {
    self.clock = ClockOffsetTracker::with_offset_ms(offset_ms);
    self
  }

  /// Returns the validated Variational Omni [`Endpoints`].
  #[inline]
  pub const fn endpoints(&self) -> &Endpoints {
    &self.endpoints
  }

  /// Returns the configured signer's [`PublicKeyHex`], if a signer is attached.
  #[inline]
  pub fn signer_public_key(&self) -> Option<&PublicKeyHex> {
    self.signer.as_deref().map(|s| s.public_key())
  }

  /// Returns the current [`ClockOffsetTracker`].
  #[inline]
  pub const fn clock(&self) -> ClockOffsetTracker {
    self.clock
  }

  /// Returns a mutable reference to the client's [`ClockOffsetTracker`].
  #[inline]
  pub const fn clock_mut(&mut self) -> &mut ClockOffsetTracker {
    &mut self.clock
  }

  /// Returns a shared reference to the backing transport.
  #[inline]
  pub const fn transport(&self) -> &T {
    &self.transport
  }

  /// Returns a mutable reference to the backing transport.
  #[inline]
  pub const fn transport_mut(&mut self) -> &mut T {
    &mut self.transport
  }

  /// Consumes this client and returns the backing transport.
  #[inline]
  pub fn into_transport(self) -> T {
    self.transport
  }
}

impl<T: AsyncHttpTransport> AsyncHttpClient<T> {
  /// Dispatches an already-encoded [`EncodedRequest`] asynchronously and returns the raw response.
  pub async fn send_encoded(
    &self,
    request: EncodedRequest,
  ) -> Result<RawHttpResponse, HttpClientError<T::Error>> {
    let raw = build_raw_request(&self.endpoints, request)?;
    self
      .transport
      .send(raw)
      .await
      .map_err(HttpClientError::Transport)
  }

  /// Encodes, signs (when required by the operation's `AuthScope`), transmits asynchronously, and
  /// decodes a typed [`HttpOperation`] using the default JSON codec and configured signer.
  ///
  /// Returns an HTTP [`Response`] wrapping `Op::Response` (preserving status, version, and
  /// headers; call [`Response::into_body`] for the decoded value). Decode failures return
  /// [`HttpClientError::Decode`] carrying [`FailedResponse`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub async fn execute<Op: HttpOperation>(
    &self,
    operation: &Op,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    let codec = DefaultJsonCodec::default();
    self.execute_with_codec(operation, &codec).await
  }

  /// Encodes, signs (when required by the operation's `AuthScope`), transmits asynchronously, and
  /// decodes a typed [`HttpOperation`] using a custom [`JsonCodec`] and configured signer.
  ///
  /// Returns an HTTP [`Response`] wrapping `Op::Response` (preserving status, version, and
  /// headers; call [`Response::into_body`] for the decoded value). Decode failures return
  /// [`HttpClientError::Decode`] carrying [`FailedResponse`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub async fn execute_with_codec<Op: HttpOperation, C: JsonCodec>(
    &self,
    operation: &Op,
    codec: &C,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    let mut encoded = operation.encode(codec)?;
    sign_with_client_signer(
      &mut encoded,
      &self.endpoints,
      self.clock,
      self.signer.as_deref(),
    )?;
    let response = self.send_encoded(encoded).await?;
    Ok(response.decode_with(|raw| operation.decode(codec, raw.status_code(), raw.body()))?)
  }

  /// Encodes, signs with a per-call [`RequestSigner`] using the client's adjusted clock,
  /// transmits asynchronously, and decodes a typed [`HttpOperation`] using the default JSON codec.
  ///
  /// Returns an HTTP [`Response`] wrapping `Op::Response` (preserving status, version, and
  /// headers; call [`Response::into_body`] for the decoded value). Decode failures return
  /// [`HttpClientError::Decode`] carrying [`FailedResponse`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub async fn execute_signed<Op: HttpOperation, S: RequestSigner>(
    &self,
    operation: &Op,
    signer: &S,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    let codec = DefaultJsonCodec::default();
    let mut encoded = operation.encode(&codec)?;
    if encoded.requires_auth() {
      let timestamp_ms = current_timestamp_ms(self.clock)?;
      encoded.sign_with(self.endpoints.environment(), timestamp_ms, signer)?;
    }
    let response = self.send_encoded(encoded).await?;
    Ok(response.decode_with(|raw| operation.decode(&codec, raw.status_code(), raw.body()))?)
  }

  /// Encodes, signs with a per-call [`RequestSigner`] at an explicit Unix millisecond timestamp,
  /// transmits asynchronously, and decodes a typed [`HttpOperation`] using the default JSON codec.
  ///
  /// Returns an HTTP [`Response`] wrapping `Op::Response` (preserving status, version, and
  /// headers; call [`Response::into_body`] for the decoded value). Decode failures return
  /// [`HttpClientError::Decode`] carrying [`FailedResponse`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub async fn execute_signed_at<Op: HttpOperation, S: RequestSigner>(
    &self,
    operation: &Op,
    timestamp_ms: i64,
    signer: &S,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    let codec = DefaultJsonCodec::default();
    self
      .execute_signed_with_codec(operation, &codec, timestamp_ms, signer)
      .await
  }

  /// Encodes, signs with a per-call [`RequestSigner`] at an explicit Unix millisecond timestamp,
  /// transmits asynchronously, and decodes a typed [`HttpOperation`] using a custom [`JsonCodec`].
  ///
  /// Returns an HTTP [`Response`] wrapping `Op::Response` (preserving status, version, and
  /// headers; call [`Response::into_body`] for the decoded value). Decode failures return
  /// [`HttpClientError::Decode`] carrying [`FailedResponse`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "std", feature = "transport", feature = "serde")))
  )]
  pub async fn execute_signed_with_codec<Op: HttpOperation, C: JsonCodec, S: RequestSigner>(
    &self,
    operation: &Op,
    codec: &C,
    timestamp_ms: i64,
    signer: &S,
  ) -> Result<Response<Op::Response>, HttpClientError<T::Error>> {
    let mut encoded = operation.encode(codec)?;
    encoded.sign_with(self.endpoints.environment(), timestamp_ms, signer)?;
    let response = self.send_encoded(encoded).await?;
    Ok(response.decode_with(|raw| operation.decode(codec, raw.status_code(), raw.body()))?)
  }
}

/// Blocking Variational Omni HTTP client backed by [`tidecurl_transport::UreqTransport`].
#[cfg(feature = "ureq")]
#[cfg_attr(docsrs, doc(cfg(all(feature = "std", feature = "ureq"))))]
pub type UreqHttpClient = SyncHttpClient<UreqTransport>;

#[cfg(feature = "ureq")]
impl UreqHttpClient {
  /// Creates a blocking `ureq` client targeting Variational Omni Mainnet with default transport
  /// settings.
  #[inline]
  pub fn mainnet() -> Self {
    Self::for_environment(Environment::Mainnet)
  }

  /// Creates a blocking `ureq` client targeting Variational Omni Testnet with default transport
  /// settings.
  #[inline]
  pub fn testnet() -> Self {
    Self::for_environment(Environment::Testnet)
  }

  /// Creates a blocking `ureq` client targeting `environment` with default transport settings.
  #[inline]
  pub fn for_environment(environment: Environment) -> Self {
    Self::official(environment, UreqTransport::new())
  }

  /// Validates both `endpoints` and `http` options and constructs a configured `ureq` client.
  pub fn from_options(
    endpoints: &EndpointOptions,
    http: &HttpClientOptions,
  ) -> Result<Self, HttpClientError<core::convert::Infallible>> {
    let endpoints = endpoints.resolve()?;
    let transport = UreqTransport::from_options(http)?;
    Ok(Self::new(endpoints, transport))
  }
}

/// Asynchronous Variational Omni HTTP client backed by [`tidecurl_transport::ReqwestTransport`].
#[cfg(feature = "reqwest")]
#[cfg_attr(docsrs, doc(cfg(all(feature = "std", feature = "reqwest"))))]
pub type ReqwestHttpClient = AsyncHttpClient<ReqwestTransport>;

#[cfg(feature = "reqwest")]
impl ReqwestHttpClient {
  /// Creates an async `reqwest` client targeting Variational Omni Mainnet with default transport
  /// settings.
  #[inline]
  pub fn mainnet() -> Self {
    Self::for_environment(Environment::Mainnet)
  }

  /// Creates an async `reqwest` client targeting Variational Omni Testnet with default transport
  /// settings.
  #[inline]
  pub fn testnet() -> Self {
    Self::for_environment(Environment::Testnet)
  }

  /// Creates an async `reqwest` client targeting `environment` with default transport settings.
  #[inline]
  pub fn for_environment(environment: Environment) -> Self {
    Self::official(environment, ReqwestTransport::new())
  }

  /// Validates both `endpoints` and `http` options and constructs a configured `reqwest` client.
  pub fn from_options(
    endpoints: &EndpointOptions,
    http: &HttpClientOptions,
  ) -> Result<Self, HttpClientError<core::convert::Infallible>> {
    let endpoints = endpoints.resolve()?;
    let transport = ReqwestTransport::from_options(http)?;
    Ok(Self::new(endpoints, transport))
  }
}

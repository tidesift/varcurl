//! Transport-blind HTTP request descriptors and the [`HttpOperation`] trait for Variational Omni.

use std::{string::String, vec::Vec};

use vitrina::View;

use crate::{
  auth::{
    BodySha256Hex, PublicKeyHex, RequestSigner, SignRequestContext, SignedHeaders,
    build_canonical_signing_message,
  },
  error::SigningError,
  http::body::EncodedBody,
  network::{AuthScope, CONTENT_TYPE_HEADER, Environment, HttpMethod},
};
#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::codec::JsonCodec,
};

/// Logical host surface targeted by an [`EncodedRequest`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum EndpointHost {
  /// Primary Variational Omni authenticated REST `/v1` API host.
  #[default]
  OmniApi,
  /// Unauthenticated legacy public market stats host (`/metadata/v2/stats`).
  LegacyStats,
}

/// Complete transport-blind HTTP request encoded by an [`HttpOperation`].
///
/// Serialize the body once via `HttpOperation::encode`, optionally sign the exact encoded bytes
/// and `path_and_query` via [`sign_with`](Self::sign_with), and transmit the exact same bytes on
/// the wire so the SHA-256 body hash matches verbatim.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(attrs(inline)))]
pub struct EncodedRequest {
  /// Target logical host (`OmniApi` or `LegacyStats`).
  #[view(get(const))]
  host: EndpointHost,
  /// HTTP method (`GET`, `POST`, or `DELETE`).
  #[view(get(const))]
  method: HttpMethod,
  /// Exact request target as transmitted on the wire (path plus raw query string, if any).
  path_and_query: String,
  /// Serialized HTTP request body (`EncodedBody::Empty` or `EncodedBody::Json`).
  body: EncodedBody,
  /// Required Variational Omni API key authorization scope.
  #[view(get(const))]
  scope: AuthScope,
  /// Whether Variational enforces single-use replay protection (`409 replayed_request`).
  #[view(get(const))]
  replay_guarded: bool,
  /// Rate-limit weight consumed by this request.
  #[view(get(const))]
  weight: u32,
  /// Attached Ed25519 authentication headers once signed.
  signed_headers: Option<SignedHeaders>,
}

impl EncodedRequest {
  /// Constructs a new unsigned [`EncodedRequest`].
  #[allow(
    clippy::too_many_arguments,
    reason = "transport-blind request carries host, method, target, body, auth scope, replay flag, and weight"
  )]
  #[inline]
  pub fn new(
    host: EndpointHost,
    method: HttpMethod,
    path_and_query: impl Into<String>,
    body: EncodedBody,
    scope: AuthScope,
    replay_guarded: bool,
    weight: u32,
  ) -> Self {
    Self {
      host,
      method,
      path_and_query: path_and_query.into(),
      body,
      scope,
      replay_guarded,
      weight,
      signed_headers: None,
    }
  }

  /// Returns `true` if this request requires Variational Ed25519 authentication headers.
  #[inline]
  pub const fn requires_auth(&self) -> bool {
    self.scope.requires_auth()
  }

  /// Returns `Some("application/json")` when a JSON body is present, or `None` otherwise.
  #[inline]
  pub const fn content_type(&self) -> Option<&'static str> {
    self.body.content_type()
  }

  /// Attaches pre-computed [`SignedHeaders`] to this request, returning `self`.
  #[inline]
  pub fn with_signed_headers(mut self, headers: SignedHeaders) -> Self {
    self.signed_headers = Some(headers);
    self
  }

  /// Attaches pre-computed [`SignedHeaders`] to this request in place.
  #[inline]
  pub fn set_signed_headers(&mut self, headers: SignedHeaders) {
    self.signed_headers = Some(headers);
  }

  /// Builds a [`SignRequestContext`] borrowing this request's exact `path_and_query` and raw body
  /// bytes for signing.
  #[inline]
  pub fn signing_context(
    &self,
    environment: Environment,
    timestamp_ms: i64,
  ) -> SignRequestContext<'_> {
    SignRequestContext::new(
      environment,
      self.method,
      self.path_and_query.as_str(),
      self.body.as_bytes(),
      timestamp_ms,
      self.scope,
      self.replay_guarded,
    )
  }

  /// Builds Variational Omni's exact 7-line canonical signing string for this request given
  /// `public_key` and `body_sha256_hex`.
  #[inline]
  pub fn canonical_signing_message(
    &self,
    environment: Environment,
    public_key: &PublicKeyHex,
    timestamp_ms: i64,
    body_sha256_hex: &BodySha256Hex,
  ) -> String {
    build_canonical_signing_message(
      environment,
      public_key,
      timestamp_ms,
      self.method,
      self.path_and_query.as_str(),
      body_sha256_hex,
    )
  }

  /// Signs this request in place using a [`RequestSigner`] implementation.
  ///
  /// For public operations ([`AuthScope::Public`]), this is a no-op and leaves
  /// `signed_headers` unset.
  pub fn sign_with<S: RequestSigner>(
    &mut self,
    environment: Environment,
    timestamp_ms: i64,
    signer: &S,
  ) -> Result<(), SigningError> {
    if !self.requires_auth() {
      return Ok(());
    }
    if timestamp_ms < 0 {
      return Err(SigningError::NegativeTimestamp);
    }
    let ctx = self.signing_context(environment, timestamp_ms);
    let headers = signer.sign_request(&ctx)?;
    self.signed_headers = Some(headers);
    Ok(())
  }

  /// Collects all HTTP headers to emit on the wire (`content-type` if a body is present, plus the
  /// three `x-variational-*` authentication headers when signed).
  pub fn headers(&self) -> Vec<(&'static str, String)> {
    let mut out = Vec::with_capacity(4);
    if let Some(content_type) = self.content_type() {
      out.push((CONTENT_TYPE_HEADER, String::from(content_type)));
    }
    if let Some(signed) = &self.signed_headers {
      out.extend(signed.header_pairs());
    }
    out
  }
}

/// Transport-blind Variational Omni HTTP operation pairing request encoding with typed response
/// decoding.
pub trait HttpOperation {
  /// Typed payload decoded from a successful 2xx response.
  type Response;

  /// Target host surface (`OmniApi` for `/v1/*` routes, `LegacyStats` for `/metadata/v2/stats`).
  const HOST: EndpointHost = EndpointHost::OmniApi;

  /// Required API key authorization scope.
  const SCOPE: AuthScope = AuthScope::Read;

  /// Whether Variational enforces single-use signature replay protection on this route.
  const REPLAY_GUARDED: bool = false;

  /// Rate-limit weight consumed by this operation.
  const WEIGHT: u32 = 1;

  /// Encodes this operation into an unsigned [`EncodedRequest`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
  )]
  fn encode<C: JsonCodec>(&self, codec: &C) -> Result<EncodedRequest, EncodeError>;

  /// Decodes an HTTP response `(status, body)` into [`Self::Response`].
  #[cfg(feature = "serde")]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
  )]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError>;
}

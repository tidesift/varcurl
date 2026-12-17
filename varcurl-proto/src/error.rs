//! Protocol encoding, decoding, signing, and endpoint configuration errors for Variational Omni.

#[cfg(any(feature = "std", feature = "alloc"))]
use std::boxed::Box;

use thiserror::Error;
#[cfg(any(feature = "std", feature = "alloc"))]
use varcurl_types::{
  Utf8Bytes,
  error::{ErrorBody, ErrorCode},
};
use vitrina::View;

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::utf8_from_string;

/// Opaque JSON serialization or deserialization error wrapper.
#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error)]
#[error("{message}")]
pub struct JsonError {
  message: Utf8Bytes,
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
impl JsonError {
  /// Creates a [`JsonError`] from a descriptive message.
  #[inline]
  pub fn new(message: impl Into<Utf8Bytes>) -> Self {
    Self {
      message: message.into(),
    }
  }

  /// Returns the underlying diagnostic message.
  #[inline]
  pub fn message(&self) -> &str {
    self.message.as_str()
  }
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
impl From<serde_json::Error> for JsonError {
  #[inline]
  fn from(err: serde_json::Error) -> Self {
    use std::string::ToString as _;
    Self {
      message: utf8_from_string(err.to_string()),
    }
  }
}

/// Request body exceeded Variational Omni's 64 KiB payload ceiling (`MAX_ORDER_BODY_BYTES`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Error, View)]
#[error("request body size {actual_bytes} bytes exceeds maximum of {max_bytes} bytes")]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct BodyTooLargeError {
  /// Encoded request body byte length.
  actual_bytes: usize,
  /// Maximum permitted body byte length.
  max_bytes: usize,
}

/// Pagination `limit` fell outside the server's valid range (`1..=500`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Error, View)]
#[error("invalid pagination limit {limit} (expected {min}..={max})")]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct InvalidLimitError {
  /// Caller-supplied limit.
  limit: u16,
  /// Inclusive minimum limit.
  min: u16,
  /// Inclusive maximum limit.
  max: u16,
}

/// Query time window had `start > end`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Error, View)]
#[error("invalid time range: start ({start_ms} ms) exceeds end ({end_ms} ms)")]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct InvalidTimeRangeError {
  /// Inclusive lower bound in Unix milliseconds.
  start_ms: i64,
  /// Inclusive upper bound in Unix milliseconds.
  end_ms: i64,
}

/// Validation error returned when parsing a hex-encoded public key, signature, or body digest.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Error, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum InvalidHexCredentialError {
  /// Value was missing the required `"0x"` prefix.
  #[error("expected `0x` hex prefix")]
  MissingPrefix,
  /// Hex string length did not match the expected byte count.
  #[error("invalid hex string length")]
  InvalidLength,
  /// Value contained a non-hexadecimal byte.
  #[error("invalid hexadecimal character")]
  InvalidHexChar,
  /// Public key or digest contained uppercase ASCII hex digits where lowercase is required.
  #[error("expected lowercase hexadecimal digits")]
  UppercaseNotAllowed,
}

/// Error returned while encoding a Variational Omni REST request.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum EncodeError {
  /// JSON serialization failed.
  #[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
  )]
  #[error("json encode error: {0}")]
  Json(JsonError),
  /// Serialized request body exceeded Variational Omni's 64 KiB cap.
  #[error("{0}")]
  BodyTooLarge(BodyTooLargeError),
  /// Pagination `limit` fell outside `1..=500`.
  #[error("{0}")]
  InvalidLimit(InvalidLimitError),
  /// Query `start` timestamp was greater than `end`.
  #[error("{0}")]
  InvalidTimeRange(InvalidTimeRangeError),
  /// Path or query parameter failed local validation.
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[error("invalid request parameter: {0}")]
  InvalidParameter(Utf8Bytes),
}

/// Non-2xx HTTP response whose body could not be decoded as a structured Variational `ErrorBody`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error, View)]
#[error("HTTP {status}: {body}")]
#[view(get(attrs(inline)))]
pub struct HttpStatusError {
  /// Raw HTTP status code.
  #[view(get(const))]
  status: u16,
  /// Truncated UTF-8 preview of the raw response body.
  body: Utf8Bytes,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl HttpStatusError {
  /// Maximum preview byte length preserved from raw error response bodies (`1024` bytes).
  pub const MAX_BODY_PREVIEW_BYTES: usize = 1024;

  /// Creates an [`HttpStatusError`] from a status code and raw response body bytes.
  #[inline]
  pub fn from_bytes(status: u16, bytes: &[u8]) -> Self {
    let preview = match core::str::from_utf8(bytes) {
      Ok(s) => truncate_utf8(s, Self::MAX_BODY_PREVIEW_BYTES),
      Err(_) => {
        let len = bytes.len().min(Self::MAX_BODY_PREVIEW_BYTES);
        let lossy = std::string::String::from_utf8_lossy(&bytes[..len]);
        return Self {
          status,
          body: utf8_from_string(lossy.into_owned()),
        };
      }
    };
    Self {
      status,
      body: Utf8Bytes::copy_from_str(preview),
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[inline]
fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
  if s.len() <= max_bytes {
    return s;
  }
  let mut idx = max_bytes;
  while idx > 0 && !s.is_char_boundary(idx) {
    idx -= 1;
  }
  &s[..idx]
}

/// Structured Variational Omni API error envelope paired with its HTTP status code.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error, View)]
#[error("HTTP {status} {body}")]
#[view(get(attrs(inline)))]
pub struct ApiErrorResponse {
  /// Raw HTTP status code returned alongside the error envelope.
  #[view(get(const))]
  status: u16,
  /// Decoded Variational Omni [`ErrorBody`].
  #[view(skip)]
  body: Box<ErrorBody>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl ApiErrorResponse {
  /// Creates an [`ApiErrorResponse`] pairing an HTTP status code with a decoded [`ErrorBody`].
  #[inline]
  pub fn new(status: u16, body: ErrorBody) -> Self {
    Self {
      status,
      body: Box::new(body),
    }
  }

  /// Borrows the inner [`ErrorBody`].
  #[inline]
  pub fn error_body(&self) -> &ErrorBody {
    &self.body
  }

  /// Consumes `self` and returns the inner [`ErrorBody`].
  #[inline]
  pub fn into_body(self) -> ErrorBody {
    *self.body
  }
}

/// Error returned while decoding a Variational Omni HTTP response.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum DecodeError {
  /// JSON deserialization failed.
  #[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
  #[cfg_attr(
    docsrs,
    doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
  )]
  #[error("json decode error: {0}")]
  Json(JsonError),
  /// Non-2xx response decoded as a structured Variational Omni [`ErrorBody`].
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[error("{0}")]
  Api(ApiErrorResponse),
  /// Non-2xx response with an empty, HTML, or unrecognized error body.
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[error("{0}")]
  HttpStatus(HttpStatusError),
  /// Response body expected to be UTF-8 text contained invalid UTF-8 bytes.
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[error("invalid UTF-8 response body: {0}")]
  InvalidUtf8(Utf8Bytes),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl DecodeError {
  /// Returns the structured [`ErrorBody`] when this error is [`DecodeError::Api`].
  #[inline]
  pub fn api_error(&self) -> Option<&ErrorBody> {
    match self {
      Self::Api(resp) => Some(resp.error_body()),
      _ => None,
    }
  }

  /// Returns the HTTP status code when this error came from a non-2xx HTTP response.
  #[inline]
  pub const fn http_status(&self) -> Option<u16> {
    match self {
      Self::Api(resp) => Some(resp.status()),
      Self::HttpStatus(err) => Some(err.status()),
      _ => None,
    }
  }

  /// Returns the machine-readable [`ErrorCode`] when this error is [`DecodeError::Api`].
  #[inline]
  pub fn error_code(&self) -> Option<&ErrorCode> {
    self.api_error().map(ErrorBody::error_code)
  }

  /// Returns `true` if the error indicates rate limiting (HTTP `429` or `rate_limited`).
  #[inline]
  pub fn is_rate_limited(&self) -> bool {
    matches!(self.http_status(), Some(429))
      || matches!(self.error_code(), Some(ErrorCode::RateLimited))
  }

  /// Returns `true` if a write timed out with an ambiguous outcome (`504` `outcome_unknown`).
  #[inline]
  pub fn is_outcome_unknown(&self) -> bool {
    matches!(self.error_code(), Some(ErrorCode::OutcomeUnknown))
  }

  /// Returns `true` if the request timestamp fell outside the server's clock skew window.
  #[inline]
  pub fn is_timestamp_out_of_window(&self) -> bool {
    matches!(self.error_code(), Some(ErrorCode::TimestampOutOfWindow))
  }

  /// Returns `true` if a `trade`-scoped write was rejected by replay protection (`409`).
  #[inline]
  pub fn is_replayed_request(&self) -> bool {
    matches!(self.error_code(), Some(ErrorCode::ReplayedRequest))
  }

  /// Returns `true` if the production beta gateway rejected the caller's IP (`ip_not_allowed`).
  #[inline]
  pub fn is_ip_not_allowed(&self) -> bool {
    matches!(self.error_code(), Some(ErrorCode::IpNotAllowed))
  }

  /// Returns the server clock in Unix milliseconds when supplied on `timestamp_out_of_window`.
  #[inline]
  pub fn server_time_ms(&self) -> Option<i64> {
    self.api_error().and_then(ErrorBody::server_time_ms)
  }

  /// Returns the server's suggested retry delay in milliseconds, if present.
  #[inline]
  pub fn retry_after_ms(&self) -> Option<u64> {
    self.api_error().and_then(ErrorBody::retry_after_ms)
  }
}

/// Error returned by a `RequestSigner` boundary implementation.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Error, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum SigningError {
  /// Credential formatting or validation failed.
  #[error("invalid signing credential: {0}")]
  InvalidCredential(#[from] InvalidHexCredentialError),
  /// Timestamp was negative or invalid for unsigned header formatting.
  #[error("request timestamp must be non-negative")]
  NegativeTimestamp,
  /// External signer or KMS backend returned an error.
  #[cfg(any(feature = "std", feature = "alloc"))]
  #[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
  #[error("signing failed: {0}")]
  Backend(Utf8Bytes),
}

/// Which endpoint URL field failed validation in `Endpoints`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Error, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum EndpointUrlField {
  /// Variational Omni REST `/v1` base URL.
  #[error("rest_base_url")]
  RestBase,
  /// Legacy unauthenticated stats API base URL.
  #[error("legacy_stats_base_url")]
  LegacyStatsBase,
}

/// Specific reason an endpoint URL override was rejected.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Error, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum InvalidEndpointUrlReason {
  /// The URL was empty after trimming.
  #[error("URL must not be empty")]
  Empty,
  /// The URL did not begin with `http://` or `https://`.
  #[error("URL must use `http://` or `https://` scheme")]
  InvalidScheme,
  /// The URL contained whitespace or control characters.
  #[error("URL must not contain whitespace or control characters")]
  InvalidCharacters,
  /// The URL contained a query string or fragment (`?` or `#`).
  #[error("base URL must not contain query or fragment")]
  ContainsQueryOrFragment,
  /// The URL had an empty host component after the scheme.
  #[error("URL must include a non-empty host")]
  MissingHost,
}

/// Validation error returned by `Endpoints::from_options`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Error, View)]
#[error("invalid {field}: {reason}")]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct EndpointConfigError {
  /// Which endpoint field failed validation.
  field: EndpointUrlField,
  /// Why the URL was rejected.
  reason: InvalidEndpointUrlReason,
}

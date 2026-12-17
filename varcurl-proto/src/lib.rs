#![doc = include_str!("../README.md")]
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, allow(unused_attributes))]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(all(not(feature = "std"), not(test), feature = "alloc"))]
extern crate alloc as std;

#[cfg(all(not(feature = "std"), test))]
#[allow(unused_extern_crates, reason = "unit tests use std in no_std builds")]
extern crate std;

/// The version of this crate, as `Cargo.toml` declares it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Pure Variational (Omni) API data models.
pub use varcurl_types as types;

#[cfg(any(feature = "std", feature = "alloc"))]
#[inline]
pub(crate) fn utf8_from_string(s: std::string::String) -> varcurl_types::Utf8Bytes {
  #[cfg(target_has_atomic = "ptr")]
  {
    varcurl_types::Utf8Bytes::from(s)
  }
  #[cfg(not(target_has_atomic = "ptr"))]
  {
    varcurl_types::Utf8Bytes::copy_from_str(s.as_str())
  }
}

/// Zero-crypto two-phase Ed25519 request signing boundaries and canonical message formatting.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod auth;
/// Deterministic clock-offset tracking for Variational Omni's asymmetric request timestamp window.
pub mod clock;
/// Configurable and validated Variational Omni REST and legacy stats endpoint URLs.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod endpoints;
/// Protocol encoding, response decoding, signing, and endpoint configuration errors.
pub mod error;
/// Transport-blind Variational Omni REST `/v1` and legacy `/metadata/v2/stats` operations.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod http;
/// Variational Omni environments, canonical hosts, signing constants, headers, and HTTP methods.
pub mod network;
/// Sliding-window weight rate-limit budget and `x-ratelimit-*` response header parsing.
pub mod rate_limit;

#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use auth::{
  BodySha256Hex, PublicKeyHex, RequestSigner, SignRequestContext, SignatureHex, SignedHeaders,
  build_canonical_signing_message, build_canonical_signing_message_raw,
};
pub use clock::{
  ClockOffsetTracker, DEFAULT_FILL_POLL_OVERLAP_MS, MAX_CLOCK_AHEAD_MS, MAX_CLOCK_BEHIND_MS,
};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use endpoints::{EndpointOptions, Endpoints};
#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub use error::JsonError;
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use error::{ApiErrorResponse, HttpStatusError};
pub use error::{
  BodyTooLargeError, DecodeError, EncodeError, EndpointConfigError, EndpointUrlField,
  InvalidEndpointUrlReason, InvalidHexCredentialError, InvalidLimitError, InvalidTimeRangeError,
  SigningError,
};
#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub use http::{DefaultJsonCodec, JsonCodec, SerdeJson};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use http::{EncodedBody, EncodedRequest, EndpointHost, HttpOperation};
pub use network::{
  AuthScope, CONTENT_TYPE_HEADER, CONTENT_TYPE_JSON, EMPTY_BODY_SHA256_HEX, Environment,
  HttpMethod, LEGACY_STATS_BASE_URL, MAINNET_BASE_URL, MAX_ORDER_BODY_BYTES, RETRY_AFTER_HEADER,
  SIGNING_SCHEME, TESTNET_BASE_URL, X_RATELIMIT_LIMIT_HEADER, X_RATELIMIT_REMAINING_HEADER,
  X_RATELIMIT_RESET_HEADER, X_REQUEST_ID_HEADER, X_REQUEST_TIMESTAMP_MS_HEADER,
  X_VARIATIONAL_KEY_HEADER, X_VARIATIONAL_SIGNATURE_HEADER,
};
pub use rate_limit::{
  DEFAULT_RATE_LIMIT_WEIGHT_PER_MIN, DEFAULT_RATE_LIMIT_WINDOW_MS, RateLimitConfig,
};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use rate_limit::{RateLimitBudget, RateLimitHeaders};

#[cfg(test)]
mod tests;

//! Zero-crypto two-phase Ed25519 request signing boundaries and canonical signing-message
//! formatting for Variational Omni.
//!
//! Variational Omni authenticates every `/v1/*` request with three HTTP headers:
//! - `x-variational-key`: `^0x[0-9a-f]{64}$` (32-byte Ed25519 public key, lowercase hex)
//! - `x-request-timestamp-ms`: `^[0-9]+$` (Unix epoch milliseconds)
//! - `x-variational-signature`: `^0x[0-9a-fA-F]{128}$` (64-byte Ed25519 signature, emitted lowercase)
//!
//! The signed payload is a 7-line UTF-8 string joined with `\n` (`0x0A`) and **no trailing
//! newline**:
//! ```text
//! variational-omni-api/v1
//! <environment>
//! <public_key>
//! <timestamp_ms>
//! <METHOD>
//! <path_and_query>
//! <sha256_body_hex>
//! ```
//!
//! This crate intentionally carries zero cryptographic dependencies. Callers or higher layers
//! implement [`RequestSigner`] (for example, backed by a local Ed25519 key, HSM, or KMS), compute
//! `SHA-256(ctx.body())` (or [`BodySha256Hex::empty`] for bodyless requests), format the canonical
//! message via [`build_canonical_signing_message`], and Ed25519-sign the raw UTF-8 bytes directly
//! without pre-hashing.

use core::fmt::{self, Write as _};
use std::string::String;

use varcurl_types::Utf8Bytes;
use vitrina::View;

use crate::{
  error::{InvalidHexCredentialError, SigningError},
  network::{
    AuthScope, EMPTY_BODY_SHA256_HEX, Environment, HttpMethod, SIGNING_SCHEME,
    X_REQUEST_TIMESTAMP_MS_HEADER, X_VARIATIONAL_KEY_HEADER, X_VARIATIONAL_SIGNATURE_HEADER,
  },
  utf8_from_string,
};

const HEX_LOWER: &[u8; 16] = b"0123456789abcdef";

fn encode_hex_lower(prefix: &str, bytes: &[u8]) -> String {
  let mut out = String::with_capacity(prefix.len() + bytes.len() * 2);
  out.push_str(prefix);
  for &b in bytes {
    out.push(HEX_LOWER[(b >> 4) as usize] as char);
    out.push(HEX_LOWER[(b & 0x0F) as usize] as char);
  }
  out
}

fn validate_hex_digits(s: &str, allow_uppercase: bool) -> Result<(), InvalidHexCredentialError> {
  for &b in s.as_bytes() {
    match b {
      b'0'..=b'9' | b'a'..=b'f' => {}
      b'A'..=b'F' => {
        if !allow_uppercase {
          return Err(InvalidHexCredentialError::UppercaseNotAllowed);
        }
      }
      _ => return Err(InvalidHexCredentialError::InvalidHexChar),
    }
  }
  Ok(())
}

/// Validated 32-byte Ed25519 public key formatted as lowercase `0x`-prefixed hex
/// (`^0x[0-9a-f]{64}$`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(get(attrs(inline)))]
pub struct PublicKeyHex {
  #[view(get(rename = as_str, doc = "Returns the lowercase `0x`-prefixed 66-character hex key."))]
  value: Utf8Bytes,
}

impl PublicKeyHex {
  /// Expected ASCII byte length (`"0x"` + 64 lowercase hex characters = `66`).
  pub const HEX_LEN: usize = 66;

  /// Validates and wraps a lowercase `0x`-prefixed 32-byte Ed25519 public key string.
  pub fn parse(s: &str) -> Result<Self, InvalidHexCredentialError> {
    let Some(hex) = s.strip_prefix("0x") else {
      return Err(InvalidHexCredentialError::MissingPrefix);
    };
    if hex.len() != 64 {
      return Err(InvalidHexCredentialError::InvalidLength);
    }
    validate_hex_digits(hex, false)?;
    Ok(Self {
      value: Utf8Bytes::copy_from_str(s),
    })
  }

  /// Formats a raw 32-byte Ed25519 public key into canonical lowercase `0x`-prefixed hex.
  #[inline]
  pub fn from_raw_bytes(bytes: &[u8; 32]) -> Self {
    Self {
      value: utf8_from_string(encode_hex_lower("0x", bytes)),
    }
  }
}

impl fmt::Display for PublicKeyHex {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.value.as_str())
  }
}

impl AsRef<str> for PublicKeyHex {
  #[inline]
  fn as_ref(&self) -> &str {
    self.value.as_str()
  }
}

/// Validated 64-byte Ed25519 signature formatted as `0x`-prefixed hex (`^0x[0-9a-fA-F]{128}$`).
///
/// Normalized to canonical lowercase hex on construction.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(get(attrs(inline)))]
pub struct SignatureHex {
  #[view(get(rename = as_str, doc = "Returns the canonical lowercase `0x`-prefixed 130-character signature."))]
  value: Utf8Bytes,
}

impl SignatureHex {
  /// Expected ASCII byte length (`"0x"` + 128 hex characters = `130`).
  pub const HEX_LEN: usize = 130;

  /// Validates and normalizes a `0x`-prefixed 64-byte Ed25519 signature string.
  pub fn parse(s: &str) -> Result<Self, InvalidHexCredentialError> {
    let Some(hex) = s.strip_prefix("0x") else {
      return Err(InvalidHexCredentialError::MissingPrefix);
    };
    if hex.len() != 128 {
      return Err(InvalidHexCredentialError::InvalidLength);
    }
    validate_hex_digits(hex, true)?;
    let lower = s.to_ascii_lowercase();
    Ok(Self {
      value: utf8_from_string(lower),
    })
  }

  /// Formats a raw 64-byte Ed25519 signature into canonical lowercase `0x`-prefixed hex.
  #[inline]
  pub fn from_raw_bytes(bytes: &[u8; 64]) -> Self {
    Self {
      value: utf8_from_string(encode_hex_lower("0x", bytes)),
    }
  }
}

impl fmt::Debug for SignatureHex {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_tuple("SignatureHex").field(&"[REDACTED]").finish()
  }
}

impl fmt::Display for SignatureHex {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.value.as_str())
  }
}

impl AsRef<str> for SignatureHex {
  #[inline]
  fn as_ref(&self) -> &str {
    self.value.as_str()
  }
}

/// Validated 64-character lowercase hex SHA-256 body digest (no `0x` prefix).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(get(attrs(inline)))]
pub struct BodySha256Hex {
  #[view(get(rename = as_str, doc = "Returns the 64-character lowercase SHA-256 hex string."))]
  value: Utf8Bytes,
}

impl BodySha256Hex {
  /// Expected ASCII byte length (`64` lowercase hex characters).
  pub const HEX_LEN: usize = 64;

  /// Returns the precomputed SHA-256 digest of the empty byte slice `b""`, used for `GET` and
  /// `DELETE` requests.
  #[inline]
  pub const fn empty() -> Self {
    Self {
      value: Utf8Bytes::from_static(EMPTY_BODY_SHA256_HEX),
    }
  }

  /// Validates and wraps a 64-character lowercase hexadecimal SHA-256 digest string.
  pub fn parse(s: &str) -> Result<Self, InvalidHexCredentialError> {
    if s.len() != Self::HEX_LEN {
      return Err(InvalidHexCredentialError::InvalidLength);
    }
    validate_hex_digits(s, false)?;
    Ok(Self {
      value: Utf8Bytes::copy_from_str(s),
    })
  }

  /// Formats a 32-byte raw SHA-256 digest into lowercase hex without a `0x` prefix.
  #[inline]
  pub fn from_digest_bytes(digest: &[u8; 32]) -> Self {
    Self {
      value: utf8_from_string(encode_hex_lower("", digest)),
    }
  }
}

impl fmt::Display for BodySha256Hex {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.value.as_str())
  }
}

impl AsRef<str> for BodySha256Hex {
  #[inline]
  fn as_ref(&self) -> &str {
    self.value.as_str()
  }
}

/// Completed Variational Omni authentication header triple attached to a signed request.
#[derive(Clone, PartialEq, Eq, Hash, View)]
#[view(get(attrs(inline)))]
pub struct SignedHeaders {
  /// Value for `x-variational-key`.
  public_key: PublicKeyHex,
  /// Value for `x-request-timestamp-ms` (non-negative Unix epoch milliseconds).
  #[view(get(const))]
  timestamp_ms: i64,
  /// Value for `x-variational-signature`.
  signature: SignatureHex,
}

impl SignedHeaders {
  /// Constructs a [`SignedHeaders`] bundle after verifying that `timestamp_ms` is non-negative.
  #[inline]
  pub fn new(
    public_key: PublicKeyHex,
    timestamp_ms: i64,
    signature: SignatureHex,
  ) -> Result<Self, SigningError> {
    if timestamp_ms < 0 {
      return Err(SigningError::NegativeTimestamp);
    }
    Ok(Self {
      public_key,
      timestamp_ms,
      signature,
    })
  }

  /// Formats the three Variational authentication HTTP headers as `(header_name, value)` pairs.
  pub fn header_pairs(&self) -> [(&'static str, String); 3] {
    let mut ts = String::with_capacity(20);
    let _ = write!(ts, "{}", self.timestamp_ms);
    [
      (
        X_VARIATIONAL_KEY_HEADER,
        String::from(self.public_key.as_str()),
      ),
      (X_REQUEST_TIMESTAMP_MS_HEADER, ts),
      (
        X_VARIATIONAL_SIGNATURE_HEADER,
        String::from(self.signature.as_str()),
      ),
    ]
  }
}

impl fmt::Debug for SignedHeaders {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("SignedHeaders")
      .field("public_key", &self.public_key)
      .field("timestamp_ms", &self.timestamp_ms)
      .field("signature", &"[REDACTED]")
      .finish()
  }
}

/// Borrowed signing input handed to [`RequestSigner::sign_request`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct SignRequestContext<'a> {
  /// Target Variational Omni deployment environment (`mainnet` or `testnet`).
  environment: Environment,
  /// HTTP method (`GET`, `POST`, or `DELETE`).
  method: HttpMethod,
  /// Exact request target as sent on the wire (`/v1/...`, with raw query if present).
  path_and_query: &'a str,
  /// Exact raw HTTP request body bytes (empty slice for `GET` and `DELETE`).
  body: &'a [u8],
  /// Request timestamp in Unix epoch milliseconds.
  timestamp_ms: i64,
  /// Required authorization scope (`Read` or `Trade`).
  scope: AuthScope,
  /// Whether this route enforces single-use replay protection (`409 replayed_request`).
  replay_guarded: bool,
}

impl<'a> SignRequestContext<'a> {
  /// Creates a [`SignRequestContext`] for signing a single request.
  #[inline]
  pub const fn new(
    environment: Environment,
    method: HttpMethod,
    path_and_query: &'a str,
    body: &'a [u8],
    timestamp_ms: i64,
    scope: AuthScope,
    replay_guarded: bool,
  ) -> Self {
    Self {
      environment,
      method,
      path_and_query,
      body,
      timestamp_ms,
      scope,
      replay_guarded,
    }
  }

  /// Target Variational Omni deployment environment.
  #[inline]
  pub const fn environment(&self) -> Environment {
    self.environment
  }

  /// HTTP method (`GET`, `POST`, or `DELETE`).
  #[inline]
  pub const fn method(&self) -> HttpMethod {
    self.method
  }

  /// Exact request target as transmitted on the wire.
  #[inline]
  pub const fn path_and_query(&self) -> &'a str {
    self.path_and_query
  }

  /// Exact raw HTTP request body bytes (empty for `GET` and `DELETE`).
  #[inline]
  pub const fn body(&self) -> &'a [u8] {
    self.body
  }

  /// Request timestamp in Unix epoch milliseconds.
  #[inline]
  pub const fn timestamp_ms(&self) -> i64 {
    self.timestamp_ms
  }

  /// Required Variational Omni authorization scope.
  #[inline]
  pub const fn scope(&self) -> AuthScope {
    self.scope
  }

  /// Whether Variational enforces single-use signature replay protection on this route.
  #[inline]
  pub const fn replay_guarded(&self) -> bool {
    self.replay_guarded
  }

  /// Builds the exact 7-line canonical signing payload given `public_key` and `body_sha256_hex`.
  #[inline]
  pub fn canonical_signing_message(
    &self,
    public_key: &PublicKeyHex,
    body_sha256_hex: &BodySha256Hex,
  ) -> String {
    build_canonical_signing_message(
      self.environment,
      public_key,
      self.timestamp_ms,
      self.method,
      self.path_and_query,
      body_sha256_hex,
    )
  }
}

/// Formats Variational Omni's exact 7-line canonical signing string for a known [`Environment`].
///
/// The seven lines are joined by `\n` (`0x0A`) with no trailing newline.
#[inline]
pub fn build_canonical_signing_message(
  environment: Environment,
  public_key: &PublicKeyHex,
  timestamp_ms: i64,
  method: HttpMethod,
  path_and_query: &str,
  body_sha256_hex: &BodySha256Hex,
) -> String {
  build_canonical_signing_message_raw(
    environment.as_str(),
    public_key,
    timestamp_ms,
    method,
    path_and_query,
    body_sha256_hex,
  )
}

/// Formats Variational Omni's exact 7-line canonical signing string using an explicit environment
/// string (for example, `"mainnet"`, `"testnet"`, or `"test"` from the official specification test
/// vector).
///
/// The seven lines are joined by `\n` (`0x0A`) with no trailing newline:
/// `variational-omni-api/v1\n<environment>\n<public_key>\n<timestamp_ms>\n<METHOD>\n<path_and_query>\n<sha256_body_hex>`
pub fn build_canonical_signing_message_raw(
  environment: &str,
  public_key: &PublicKeyHex,
  timestamp_ms: i64,
  method: HttpMethod,
  path_and_query: &str,
  body_sha256_hex: &BodySha256Hex,
) -> String {
  let capacity = SIGNING_SCHEME.len()
    + environment.len()
    + public_key.as_str().len()
    + 20
    + method.as_str().len()
    + path_and_query.len()
    + body_sha256_hex.as_str().len()
    + 6;
  let mut out = String::with_capacity(capacity);
  let _ = write!(
    out,
    "{SIGNING_SCHEME}\n{environment}\n{}\n{timestamp_ms}\n{}\n{path_and_query}\n{}",
    public_key.as_str(),
    method.as_str(),
    body_sha256_hex.as_str(),
  );
  out
}

/// Zero-crypto two-phase request signing boundary for Variational Omni `/v1` requests.
///
/// Implementations supply `SHA-256(ctx.body())` (or [`BodySha256Hex::empty`] when `ctx.body()` is
/// empty), build the canonical message via [`SignRequestContext::canonical_signing_message`], sign
/// the raw UTF-8 bytes directly with Ed25519 (no pre-hash), and return [`SignedHeaders`].
pub trait RequestSigner {
  /// Returns the signer's lowercase `0x`-prefixed 32-byte Ed25519 public key.
  fn public_key(&self) -> &PublicKeyHex;

  /// Produces signed Variational authentication headers for the given request context.
  fn sign_request(&self, ctx: &SignRequestContext<'_>) -> Result<SignedHeaders, SigningError>;
}

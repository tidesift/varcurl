//! Variational Omni environments, canonical host URLs, signing constants, headers, and HTTP
//! methods.

use vitrina::View;

/// Canonical Variational Omni mainnet REST `/v1` base URL (no trailing slash).
pub const MAINNET_BASE_URL: &str = "https://api.omni.variational.io";

/// Canonical Variational Omni testnet REST `/v1` base URL (no trailing slash).
pub const TESTNET_BASE_URL: &str = "https://api.omni.testnet.variational.io";

/// Legacy unauthenticated public stats API base URL (`GET /metadata/v2/stats`).
pub const LEGACY_STATS_BASE_URL: &str =
  "https://omni-client-api.prod.ap-northeast-1.variational.io";

/// First line of Variational Omni's 7-line canonical signing payload.
pub const SIGNING_SCHEME: &str = "variational-omni-api/v1";

/// Lowercase hexadecimal SHA-256 digest of the empty byte slice `b""`, used for bodyless requests
/// (`GET` and `DELETE`).
pub const EMPTY_BODY_SHA256_HEX: &str =
  "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

/// Maximum request body size enforced by `POST /v1/orders` (64 KiB = `65_536` bytes).
pub const MAX_ORDER_BODY_BYTES: usize = 65_536;

/// HTTP header carrying the caller's 32-byte lowercase hex Ed25519 public key (`0x...`).
pub const X_VARIATIONAL_KEY_HEADER: &str = "x-variational-key";

/// HTTP header carrying the caller's Unix epoch timestamp in milliseconds.
pub const X_REQUEST_TIMESTAMP_MS_HEADER: &str = "x-request-timestamp-ms";

/// HTTP header carrying the 64-byte hex Ed25519 signature (`0x...`).
pub const X_VARIATIONAL_SIGNATURE_HEADER: &str = "x-variational-signature";

/// HTTP response header reporting the total sliding-window rate-limit weight.
pub const X_RATELIMIT_LIMIT_HEADER: &str = "x-ratelimit-limit";

/// HTTP response header reporting remaining rate-limit weight in the active window.
pub const X_RATELIMIT_REMAINING_HEADER: &str = "x-ratelimit-remaining";

/// HTTP response header reporting the Unix epoch second when full weight restores.
pub const X_RATELIMIT_RESET_HEADER: &str = "x-ratelimit-reset";

/// HTTP response header carrying Variational's server-assigned request correlation ID.
pub const X_REQUEST_ID_HEADER: &str = "x-request-id";

/// HTTP response header reporting whole-second backoff duration on HTTP `429` or `503`.
pub const RETRY_AFTER_HEADER: &str = "retry-after";

/// Standard HTTP `content-type` header name.
pub const CONTENT_TYPE_HEADER: &str = "content-type";

/// JSON media type required on Variational Omni requests with a body (excluded from signing).
pub const CONTENT_TYPE_JSON: &str = "application/json";

/// Target Variational Omni deployment environment.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(
  view = copy,
  as_str(attrs(inline), doc = "Returns the signing environment label (`\"mainnet\"` or `\"testnet\"`)."),
  display,
  is(attrs(inline)),
)]
pub enum Environment {
  /// Production mainnet (`https://api.omni.variational.io`, signing label `"mainnet"`).
  #[default]
  #[view(str = "mainnet")]
  Mainnet,
  /// Public testnet (`https://api.omni.testnet.variational.io`, signing label `"testnet"`).
  #[view(str = "testnet")]
  Testnet,
}

impl Environment {
  /// Returns the canonical REST `/v1` base URL (without trailing slash) for this environment.
  #[inline]
  pub const fn base_url(self) -> &'static str {
    match self {
      Self::Mainnet => MAINNET_BASE_URL,
      Self::Testnet => TESTNET_BASE_URL,
    }
  }

  /// Returns the canonical unauthenticated legacy public stats base URL.
  #[inline]
  pub const fn legacy_stats_url(self) -> &'static str {
    let _ = self;
    LEGACY_STATS_BASE_URL
  }
}

/// HTTP methods used by Variational Omni REST endpoints.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline), doc = "Returns the uppercase HTTP verb (`\"GET\"`, `\"POST\"`, or `\"DELETE\"`)."),
  display,
  is(attrs(inline)),
)]
pub enum HttpMethod {
  /// HTTP `GET`.
  #[view(str = "GET")]
  Get,
  /// HTTP `POST`.
  #[view(str = "POST")]
  Post,
  /// HTTP `DELETE`.
  #[view(str = "DELETE")]
  Delete,
}

/// Required API key authorization scope for an operation.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline), doc = "Returns the canonical scope label (`\"public\"`, `\"read\"`, or `\"trade\"`)."),
  display,
  is(attrs(inline)),
)]
pub enum AuthScope {
  /// Unauthenticated public legacy endpoint (`/metadata/v2/stats`).
  #[view(str = "public")]
  Public,
  /// Signed request requiring at least `read` scope (all read-only `/v1/*` routes).
  #[view(str = "read")]
  Read,
  /// Signed mutation requiring `trade` scope (`POST /v1/orders`, `DELETE /v1/orders*`).
  #[view(str = "trade")]
  Trade,
}

impl AuthScope {
  /// Returns `true` if this scope requires Variational Ed25519 authentication headers.
  #[inline]
  pub const fn requires_auth(self) -> bool {
    !matches!(self, Self::Public)
  }
}

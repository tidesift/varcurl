//! Sliding-window weight rate-limit budget and Variational Omni `x-ratelimit-*` response header
//! parsing, backed by `tidecurl_utils::SlidingWindowBudget`.
//!
//! Variational Omni enforces a sliding 60-second weight window (early-access default: `60` weight
//! per minute) and returns `x-ratelimit-limit`, `x-ratelimit-remaining`, `x-ratelimit-reset`,
//! `x-request-id`, and `retry-after` headers on responses.

#[cfg(any(feature = "std", feature = "alloc"))]
use core::time::Duration;

#[cfg(any(feature = "std", feature = "alloc"))]
use tidecurl_utils::{SlidingWindowBudget, SlidingWindowConfig, parse_retry_after_secs};
#[cfg(any(feature = "std", feature = "alloc"))]
use varcurl_types::RequestId;
use vitrina::View;

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::network::{
  RETRY_AFTER_HEADER, X_RATELIMIT_LIMIT_HEADER, X_RATELIMIT_REMAINING_HEADER,
  X_RATELIMIT_RESET_HEADER, X_REQUEST_ID_HEADER,
};

/// Default early-access Variational Omni rate-limit weight per 60-second window (`60`).
pub const DEFAULT_RATE_LIMIT_WEIGHT_PER_MIN: u32 = 60;

/// Sliding rate-limit window duration in milliseconds (`60_000` ms = 60 seconds).
pub const DEFAULT_RATE_LIMIT_WINDOW_MS: u64 = 60_000;

/// Configuration for `RateLimitBudget`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct RateLimitConfig {
  /// Maximum weight permitted inside a single sliding window.
  max_weight: u32,
  /// Sliding window duration in milliseconds.
  window_ms: u64,
}

impl RateLimitConfig {
  /// Default Variational Omni early-access configuration (`60` weight per `60_000` ms).
  pub const EARLY_ACCESS: Self = Self {
    max_weight: DEFAULT_RATE_LIMIT_WEIGHT_PER_MIN,
    window_ms: DEFAULT_RATE_LIMIT_WINDOW_MS,
  };
}

impl Default for RateLimitConfig {
  #[inline]
  fn default() -> Self {
    Self::EARLY_ACCESS
  }
}

/// Parsed Variational Omni rate-limit and correlation response headers.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(get(attrs(inline)))]
pub struct RateLimitHeaders {
  /// Total window weight from `x-ratelimit-limit`.
  #[view(get(const))]
  limit: Option<u32>,
  /// Remaining window weight from `x-ratelimit-remaining`.
  #[view(get(const))]
  remaining: Option<u32>,
  /// Unix epoch seconds when full budget restores, from `x-ratelimit-reset`.
  #[view(get(const))]
  reset_epoch_secs: Option<u64>,
  /// Whole-second retry delay from `retry-after` on HTTP `429` or `503`.
  #[view(get(const))]
  retry_after_secs: Option<u64>,
  /// Server-generated request correlation ID from `x-request-id`.
  request_id: Option<RequestId>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl RateLimitHeaders {
  /// Parses Variational rate-limit and correlation headers from any iterator of `(name, value)`
  /// pairs using ASCII case-insensitive header name matching.
  pub fn parse<I, K, V>(headers: I) -> Self
  where
    I: IntoIterator<Item = (K, V)>,
    K: AsRef<str>,
    V: AsRef<str>,
  {
    let mut out = Self::default();
    for (name, value) in headers {
      let key = name.as_ref();
      let val = value.as_ref().trim();
      if key.eq_ignore_ascii_case(X_RATELIMIT_LIMIT_HEADER) {
        out.limit = val.parse::<u32>().ok();
      } else if key.eq_ignore_ascii_case(X_RATELIMIT_REMAINING_HEADER) {
        out.remaining = val.parse::<u32>().ok();
      } else if key.eq_ignore_ascii_case(X_RATELIMIT_RESET_HEADER) {
        out.reset_epoch_secs = val.parse::<u64>().ok();
      } else if key.eq_ignore_ascii_case(RETRY_AFTER_HEADER) {
        out.retry_after_secs = parse_retry_after_secs(val).map(|d| d.as_secs());
      } else if key.eq_ignore_ascii_case(X_REQUEST_ID_HEADER) && !val.is_empty() {
        out.request_id = Some(RequestId::from(val));
      }
    }
    out
  }

  /// Returns `retry_after_secs` as a [`Duration`], if present.
  #[inline]
  pub const fn retry_after(&self) -> Option<Duration> {
    match self.retry_after_secs {
      Some(secs) => Some(Duration::from_secs(secs)),
      None => None,
    }
  }
}

/// Deterministic sliding-window weight rate-limit budget for Variational Omni `/v1` requests.
///
/// Tracks request weight entries without touching a system clock and supports reconciling local
/// state directly from Variational's `x-ratelimit-*` and `retry-after` response headers.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateLimitBudget {
  inner: SlidingWindowBudget,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl RateLimitBudget {
  /// Creates a new [`RateLimitBudget`] with the supplied configuration.
  #[inline]
  pub const fn new(config: RateLimitConfig) -> Self {
    Self {
      inner: SlidingWindowBudget::new(SlidingWindowConfig::new(
        config.max_weight(),
        config.window_ms(),
      )),
    }
  }

  /// Creates a [`RateLimitBudget`] using Variational's early-access default (`60` weight / 60 s).
  #[inline]
  pub const fn early_access() -> Self {
    Self::new(RateLimitConfig::EARLY_ACCESS)
  }

  /// Returns the active [`RateLimitConfig`].
  #[inline]
  pub const fn config(&self) -> RateLimitConfig {
    let cfg = self.inner.config();
    RateLimitConfig::new(cfg.max_weight(), cfg.window_ms())
  }

  /// Evicts expired entries and expired `retry-after` cooldowns relative to `now_ms`.
  #[inline]
  pub fn prune(&mut self, now_ms: u64) {
    self.inner.prune(now_ms);
  }

  /// Returns the currently used weight within the sliding window at `now_ms`.
  #[inline]
  pub fn used(&mut self, now_ms: u64) -> u32 {
    self.inner.used(now_ms)
  }

  /// Returns the remaining available weight at `now_ms`.
  #[inline]
  pub fn remaining(&mut self, now_ms: u64) -> u32 {
    self.inner.remaining(now_ms)
  }

  /// Returns `true` if a request with `weight` can execute immediately at `now_ms`.
  #[inline]
  pub fn can_acquire(&mut self, now_ms: u64, weight: u32) -> bool {
    self.inner.can_acquire(now_ms, weight)
  }

  /// Returns `None` if `weight` is immediately available at `now_ms`, or `Some(wait)` indicating
  /// how long to wait before enough weight becomes available.
  #[inline]
  pub fn retry_after(&mut self, now_ms: u64, weight: u32) -> Option<Duration> {
    self.inner.retry_after(now_ms, weight)
  }

  /// Attempts to acquire `weight` units at `now_ms`, recording the usage on success or returning
  /// the suggested wait [`Duration`] on exhaustion.
  #[inline]
  pub fn try_acquire(&mut self, now_ms: u64, weight: u32) -> Result<(), Duration> {
    self.inner.try_acquire(now_ms, weight)
  }

  /// Reconciles local budget accounting with authoritative `x-ratelimit-*` and `retry-after`
  /// headers returned by Variational Omni at `now_ms`.
  pub fn sync_from_headers(&mut self, now_ms: u64, headers: &RateLimitHeaders) {
    self.inner.prune(now_ms);
    if let Some(limit) = headers.limit() {
      self.inner.set_max_weight(limit);
    }
    if let Some(retry_secs) = headers.retry_after_secs() {
      self.inner.block_for_secs(now_ms, retry_secs);
    }
    if let Some(remaining) = headers.remaining() {
      let reset_ms = headers.reset_epoch_secs().map(|s| s.saturating_mul(1_000));
      self
        .inner
        .reconcile_server_remaining(now_ms, remaining, reset_ms);
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl Default for RateLimitBudget {
  #[inline]
  fn default() -> Self {
    Self::early_access()
  }
}

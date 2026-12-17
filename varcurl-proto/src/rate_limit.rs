//! Sliding-window weight rate-limit budget and Variational Omni `x-ratelimit-*` response header
//! parsing.
//!
//! Variational Omni enforces a sliding 60-second weight window (early-access default: `60` weight
//! per minute) and returns `x-ratelimit-limit`, `x-ratelimit-remaining`, `x-ratelimit-reset`,
//! `x-request-id`, and `retry-after` headers on responses.

#[cfg(any(feature = "std", feature = "alloc"))]
use core::time::Duration;
#[cfg(any(feature = "std", feature = "alloc"))]
use std::collections::VecDeque;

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
        out.retry_after_secs = val.parse::<u64>().ok();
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
  config: RateLimitConfig,
  entries: VecDeque<(u64, u32)>,
  used_weight: u32,
  blocked_until_ms: Option<u64>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl RateLimitBudget {
  /// Creates a new [`RateLimitBudget`] with the supplied configuration.
  #[inline]
  pub const fn new(config: RateLimitConfig) -> Self {
    Self {
      config,
      entries: VecDeque::new(),
      used_weight: 0,
      blocked_until_ms: None,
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
    self.config
  }

  /// Evicts expired entries and expired `retry-after` cooldowns relative to `now_ms`.
  pub fn prune(&mut self, now_ms: u64) {
    let window = self.config.window_ms();
    while let Some(&(ts, weight)) = self.entries.front() {
      if now_ms.saturating_sub(ts) >= window {
        self.entries.pop_front();
        self.used_weight = self.used_weight.saturating_sub(weight);
      } else {
        break;
      }
    }
    if let Some(until) = self.blocked_until_ms
      && now_ms >= until
    {
      self.blocked_until_ms = None;
    }
  }

  /// Returns the currently used weight within the sliding window at `now_ms`.
  #[inline]
  pub fn used(&mut self, now_ms: u64) -> u32 {
    self.prune(now_ms);
    self.used_weight
  }

  /// Returns the remaining available weight at `now_ms`.
  #[inline]
  pub fn remaining(&mut self, now_ms: u64) -> u32 {
    self.prune(now_ms);
    if self.blocked_until_ms.is_some() {
      return 0;
    }
    self.config.max_weight().saturating_sub(self.used_weight)
  }

  /// Returns `true` if a request with `weight` can execute immediately at `now_ms`.
  #[inline]
  pub fn can_acquire(&mut self, now_ms: u64, weight: u32) -> bool {
    self.retry_after(now_ms, weight).is_none()
  }

  /// Returns `None` if `weight` is immediately available at `now_ms`, or `Some(wait)` indicating
  /// how long to wait before enough weight becomes available.
  pub fn retry_after(&mut self, now_ms: u64, weight: u32) -> Option<Duration> {
    self.prune(now_ms);
    let mut required_wait_ms = 0_u64;
    if let Some(until) = self.blocked_until_ms
      && until > now_ms
    {
      required_wait_ms = until - now_ms;
    }

    let max = self.config.max_weight();
    if weight == 0 {
      return (required_wait_ms > 0).then(|| Duration::from_millis(required_wait_ms));
    }
    if weight > max {
      let wait = required_wait_ms.max(self.config.window_ms());
      return Some(Duration::from_millis(wait));
    }
    if self.used_weight.saturating_add(weight) <= max {
      return (required_wait_ms > 0).then(|| Duration::from_millis(required_wait_ms));
    }

    let deficit = self.used_weight.saturating_add(weight).saturating_sub(max);
    let mut freed = 0_u32;
    let window = self.config.window_ms();
    for &(ts, entry_weight) in &self.entries {
      freed = freed.saturating_add(entry_weight);
      if freed >= deficit {
        let expires_at = ts.saturating_add(window);
        let wait = expires_at.saturating_sub(now_ms);
        required_wait_ms = required_wait_ms.max(wait);
        break;
      }
    }
    Some(Duration::from_millis(required_wait_ms.max(1)))
  }

  /// Attempts to acquire `weight` units at `now_ms`, recording the usage on success or returning
  /// the suggested wait [`Duration`] on exhaustion.
  pub fn try_acquire(&mut self, now_ms: u64, weight: u32) -> Result<(), Duration> {
    if let Some(wait) = self.retry_after(now_ms, weight) {
      return Err(wait);
    }
    if weight > 0 {
      self.entries.push_back((now_ms, weight));
      self.used_weight = self.used_weight.saturating_add(weight);
    }
    Ok(())
  }

  /// Reconciles local budget accounting with authoritative `x-ratelimit-*` and `retry-after`
  /// headers returned by Variational Omni at `now_ms`.
  pub fn sync_from_headers(&mut self, now_ms: u64, headers: &RateLimitHeaders) {
    self.prune(now_ms);
    if let Some(limit) = headers.limit() {
      self.config = RateLimitConfig::new(limit, self.config.window_ms());
    }
    if let Some(retry_secs) = headers.retry_after_secs() {
      let until = now_ms.saturating_add(retry_secs.saturating_mul(1_000));
      self.blocked_until_ms = Some(
        self
          .blocked_until_ms
          .map_or(until, |existing| existing.max(until)),
      );
    }
    if let Some(remaining) = headers.remaining() {
      let max = self.config.max_weight();
      let server_used = max.saturating_sub(remaining);
      if server_used > self.used_weight {
        let delta = server_used - self.used_weight;
        let synthetic_ts = headers
          .reset_epoch_secs()
          .and_then(|reset_secs| {
            let reset_ms = reset_secs.saturating_mul(1_000);
            reset_ms.checked_sub(self.config.window_ms())
          })
          .unwrap_or(now_ms)
          .min(now_ms);
        if let Some(&(front_ts, _)) = self.entries.front()
          && synthetic_ts < front_ts
        {
          self.entries.push_front((synthetic_ts, delta));
        } else {
          self.entries.push_back((synthetic_ts, delta));
        }
        self.used_weight = self.used_weight.saturating_add(delta);
      }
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

//! Deterministic clock-offset tracking for Variational Omni's asymmetric timestamp window and
//! late-indexed fill polling overlap, backed by `tidecurl_utils::ClockOffsetTracker`.
//!
//! Variational Omni validates `x-request-timestamp-ms` against an asymmetric clock-skew window:
//! `server_time_ms - 5_000 <= timestamp_ms <= server_time_ms + 1_000`. When a request is rejected
//! with `timestamp_out_of_window`, `ErrorBody::server_time_ms` reports the server's reference
//! clock so callers can adjust [`ClockOffsetTracker`] and re-sign.

/// Maximum milliseconds a client request timestamp may lag behind Variational's server clock
/// (`5_000` ms).
pub const MAX_CLOCK_BEHIND_MS: i64 = 5_000;

/// Maximum milliseconds a client request timestamp may lead Variational's server clock
/// (`1_000` ms).
pub const MAX_CLOCK_AHEAD_MS: i64 = 1_000;

/// Recommended backward overlap window when polling `GET /v1/fills` (`10_000` ms).
///
/// Confirmed fills may appear several seconds after their `created_at` timestamp; Variational
/// recommends polling with `start` set 10 seconds before the newest observed fill and
/// deduplicating by `trade_id`.
pub const DEFAULT_FILL_POLL_OVERLAP_MS: i64 = 10_000;

/// Pure deterministic tracker for the signed offset between Variational's server clock and a
/// caller-supplied local clock (`offset_ms = server_time_ms - local_time_ms`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default)]
pub struct ClockOffsetTracker {
  inner: tidecurl_utils::ClockOffsetTracker,
}

impl ClockOffsetTracker {
  /// Creates a [`ClockOffsetTracker`] initialized with zero clock skew.
  #[inline]
  pub const fn new() -> Self {
    Self {
      inner: tidecurl_utils::ClockOffsetTracker::new(),
    }
  }

  /// Creates a [`ClockOffsetTracker`] seeded with an explicit signed offset in milliseconds.
  #[inline]
  pub const fn with_offset_ms(offset_ms: i64) -> Self {
    Self {
      inner: tidecurl_utils::ClockOffsetTracker::with_offset_ms(offset_ms),
    }
  }

  /// Returns the current estimated signed offset in milliseconds (`server - local`).
  #[inline]
  pub const fn offset_ms(self) -> i64 {
    self.inner.offset_ms()
  }

  /// Applies the current offset to a caller-supplied local timestamp in Unix milliseconds.
  #[inline]
  pub const fn adjusted_timestamp_ms(self, local_now_ms: i64) -> i64 {
    self.inner.adjusted_timestamp_ms(local_now_ms)
  }

  /// Updates the tracked offset from a server reference timestamp (such as
  /// `ErrorBody::server_time_ms` on `timestamp_out_of_window`) and returns the new offset in
  /// milliseconds.
  #[inline]
  pub const fn adjust_from_server_time_ms(
    &mut self,
    local_now_ms: i64,
    server_time_ms: i64,
  ) -> i64 {
    self
      .inner
      .adjust_from_server_time_ms(local_now_ms, server_time_ms)
  }

  /// Resets the tracked offset back to zero.
  #[inline]
  pub const fn reset(&mut self) {
    self.inner.reset();
  }

  /// Returns `true` if `timestamp_ms` falls within Variational Omni's accepted asymmetric clock
  /// window relative to `server_time_ms`:
  /// `server_time_ms - 5_000 <= timestamp_ms <= server_time_ms + 1_000`.
  #[inline]
  pub const fn is_within_window(timestamp_ms: i64, server_time_ms: i64) -> bool {
    tidecurl_utils::ClockOffsetTracker::is_within_window(
      timestamp_ms,
      server_time_ms,
      MAX_CLOCK_BEHIND_MS,
      MAX_CLOCK_AHEAD_MS,
    )
  }

  /// Computes the recommended `start` timestamp in Unix milliseconds for incremental fill polling
  /// (`newest_fill_ms - DEFAULT_FILL_POLL_OVERLAP_MS`).
  #[inline]
  pub const fn recommended_fill_poll_start_ms(newest_fill_ms: i64) -> i64 {
    newest_fill_ms.saturating_sub(DEFAULT_FILL_POLL_OVERLAP_MS)
  }
}

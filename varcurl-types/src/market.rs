use derive_more::Display;
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use vitrina::View;

use crate::{Decimal, MarginMode, PricePrecision, Symbol};

/// API-wide availability state returned by `GET /v1/status`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum ApiStatus {
  /// API is operating normally (`"ok"`).
  Ok,
  /// Only order cancellations are accepted (`"cancel_only"`, reserved).
  CancelOnly,
  /// API is undergoing maintenance (`"maintenance"`, reserved).
  Maintenance,
  /// An API status string not yet explicitly modeled by this crate.
  Other(SmolStr),
}

impl ApiStatus {
  /// Returns the wire-format API status string.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Ok => "ok",
      Self::CancelOnly => "cancel_only",
      Self::Maintenance => "maintenance",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "ok" => Self::Ok,
      "cancel_only" => Self::CancelOnly,
      "maintenance" => Self::Maintenance,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(ApiStatus, "an API availability status");

/// Response body returned by `GET /v1/status`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Status {
  /// API-wide availability state.
  status: ApiStatus,
}

/// Trading status for an individual market returned in [`Instrument::status`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum MarketStatus {
  /// Market is open for trading (`"open"`).
  Open,
  /// Market is outside scheduled trading hours (`"closed"`).
  Closed,
  /// Market is halted (`"halted"`).
  Halted,
  /// A market status string not yet explicitly modeled by this crate.
  Other(SmolStr),
}

impl MarketStatus {
  /// Returns the wire-format market status string.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Open => "open",
      Self::Closed => "closed",
      Self::Halted => "halted",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "open" => Self::Open,
      "closed" => Self::Closed,
      "halted" => Self::Halted,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(MarketStatus, "a market trading status");

/// Listed market specification and order rules returned by `GET /v1/instruments` and
/// `GET /v1/instruments/{symbol}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Instrument {
  /// Public instrument symbol (for example, `BTC-PERP` or `XAU-SWAP`).
  symbol: Symbol,
  /// Underlying asset code (for example, `BTC` or `XAU`).
  #[view(get(const = false))]
  underlying: SmolStr,
  /// Settlement asset code (for example, `USDC`).
  #[view(get(const = false))]
  settlement_asset: SmolStr,
  /// Underlying units per external contract. API order and position sizes are already expressed in
  /// underlying units, so notional is `abs(size) * price` without re-applying this multiplier.
  contract_multiplier: i32,
  /// Price precision limits enforced on submitted orders.
  price_precision: PricePrecision,
  /// Minimum order notional in USDC.
  min_notional: Decimal,
  /// Whether only reduce-only orders are currently accepted on this instrument.
  close_only: bool,
  /// Margin modes supported by this instrument.
  margin_modes: std::vec::Vec<MarginMode>,
  /// Current trading status, or `None` if no status update has been received yet.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  status: Option<MarketStatus>,
  /// Required order size increment, or `None` when no positive price is available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  size_step: Option<Decimal>,
  /// Next scheduled session opening time (`None` for 24/7 markets).
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_timestamp_millis"
    )
  )]
  next_open_at: Option<Timestamp>,
  /// Next scheduled session closing time (`None` for 24/7 markets).
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_timestamp_millis"
    )
  )]
  next_close_at: Option<Timestamp>,
  /// Scheduled delisting timestamp, if a delisting has been scheduled.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_timestamp_millis"
    )
  )]
  scheduled_delist_at: Option<Timestamp>,
}

/// Latest mark and index prices for one instrument returned by `GET /v1/tickers` and
/// `GET /v1/tickers/{symbol}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Ticker {
  /// Instrument symbol.
  symbol: Symbol,
  /// Latest mark price, or `None` until the first quote is received.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_price: Option<Decimal>,
  /// Latest index price, or `None` until the first quote is received.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  index_price: Option<Decimal>,
  /// Timestamp of the last received quote, or `None` until the first quote is received.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_timestamp_millis"
    )
  )]
  updated_at: Option<Timestamp>,
}

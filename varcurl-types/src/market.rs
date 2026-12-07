use derive_more::{Display, IsVariant, TryUnwrap, Unwrap};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{Decimal, MarginMode, PricePrecision, Symbol};

/// API-wide availability state returned by `GET /v1/status`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap, Display)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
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
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Status {
  status: ApiStatus,
}

impl Status {
  /// Returns the API-wide availability state.
  #[inline]
  pub const fn status(&self) -> &ApiStatus {
    &self.status
  }
}

/// Trading status for an individual market returned in [`Instrument::status`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap, Display)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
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
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Instrument {
  symbol: Symbol,
  underlying: SmolStr,
  settlement_asset: SmolStr,
  contract_multiplier: i32,
  price_precision: PricePrecision,
  min_notional: Decimal,
  close_only: bool,
  margin_modes: std::vec::Vec<MarginMode>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  status: Option<MarketStatus>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  size_step: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_timestamp_millis"
    )
  )]
  next_open_at: Option<Timestamp>,
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_timestamp_millis"
    )
  )]
  next_close_at: Option<Timestamp>,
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

impl Instrument {
  /// Public instrument symbol (for example, `BTC-PERP` or `XAU-SWAP`).
  #[inline]
  pub const fn symbol(&self) -> &Symbol {
    &self.symbol
  }

  /// Underlying asset code (for example, `BTC` or `XAU`).
  #[inline]
  pub fn underlying(&self) -> &str {
    self.underlying.as_str()
  }

  /// Settlement asset code (for example, `USDC`).
  #[inline]
  pub fn settlement_asset(&self) -> &str {
    self.settlement_asset.as_str()
  }

  /// Underlying units per external contract. API order and position sizes are already expressed in
  /// underlying units, so notional is `abs(size) * price` without re-applying this multiplier.
  #[inline]
  pub const fn contract_multiplier(&self) -> i32 {
    self.contract_multiplier
  }

  /// Price precision limits enforced on submitted orders.
  #[inline]
  pub const fn price_precision(&self) -> PricePrecision {
    self.price_precision
  }

  /// Minimum order notional in USDC.
  #[inline]
  pub const fn min_notional(&self) -> Decimal {
    self.min_notional
  }

  /// Whether only reduce-only orders are currently accepted on this instrument.
  #[inline]
  pub const fn close_only(&self) -> bool {
    self.close_only
  }

  /// Margin modes supported by this instrument.
  #[inline]
  pub fn margin_modes(&self) -> &[MarginMode] {
    &self.margin_modes
  }

  /// Current trading status, or `None` if no status update has been received yet.
  #[inline]
  pub const fn status(&self) -> Option<&MarketStatus> {
    self.status.as_ref()
  }

  /// Required order size increment, or `None` when no positive price is available.
  #[inline]
  pub const fn size_step(&self) -> Option<Decimal> {
    self.size_step
  }

  /// Next scheduled session opening time (`None` for 24/7 markets).
  #[inline]
  pub const fn next_open_at(&self) -> Option<Timestamp> {
    self.next_open_at
  }

  /// Next scheduled session closing time (`None` for 24/7 markets).
  #[inline]
  pub const fn next_close_at(&self) -> Option<Timestamp> {
    self.next_close_at
  }

  /// Scheduled delisting timestamp, if a delisting has been scheduled.
  #[inline]
  pub const fn scheduled_delist_at(&self) -> Option<Timestamp> {
    self.scheduled_delist_at
  }
}

/// Latest mark and index prices for one instrument returned by `GET /v1/tickers` and
/// `GET /v1/tickers/{symbol}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Ticker {
  symbol: Symbol,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_price: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  index_price: Option<Decimal>,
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

impl Ticker {
  /// Instrument symbol.
  #[inline]
  pub const fn symbol(&self) -> &Symbol {
    &self.symbol
  }

  /// Latest mark price, or `None` until the first quote is received.
  #[inline]
  pub const fn mark_price(&self) -> Option<Decimal> {
    self.mark_price
  }

  /// Latest index price, or `None` until the first quote is received.
  #[inline]
  pub const fn index_price(&self) -> Option<Decimal> {
    self.index_price
  }

  /// Timestamp of the last received quote, or `None` until the first quote is received.
  #[inline]
  pub const fn updated_at(&self) -> Option<Timestamp> {
    self.updated_at
  }
}

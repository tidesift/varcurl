use derive_more::{Display, IsVariant};
#[cfg(any(feature = "std", feature = "alloc"))]
use derive_more::{TryUnwrap, Unwrap};
#[cfg(any(feature = "std", feature = "alloc"))]
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
#[cfg(any(feature = "std", feature = "alloc"))]
use smol_str::SmolStr;

use crate::error::ParseContractTypeError;

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::{Decimal, Symbol};

/// Contract category reported in `GET /metadata/v2/stats` listings (`"perpetual"` or `"swap"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[display("{}", self.as_str())]
pub enum ContractType {
  /// Perpetual futures contract (`"perpetual"`).
  Perpetual,
  /// Daily-funded swap contract (`"swap"`).
  Swap,
}

impl ContractType {
  /// Returns the wire-format contract type string.
  #[inline]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Perpetual => "perpetual",
      Self::Swap => "swap",
    }
  }

  fn from_str_inner(s: &str) -> Result<Self, ParseContractTypeError> {
    match s {
      "perpetual" => Ok(Self::Perpetual),
      "swap" => Ok(Self::Swap),
      _ => Err(ParseContractTypeError(())),
    }
  }
}

closed_str_enum_impls!(ContractType, ParseContractTypeError);

/// Deprecated loss-refund pool metrics retained on `GET /metadata/v2/stats`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LossRefund {
  pool_size: Decimal,
  refunded_24h: Decimal,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl LossRefund {
  /// Deprecated pool size (always `"0"`).
  #[inline]
  pub const fn pool_size(&self) -> Decimal {
    self.pool_size
  }

  /// Deprecated 24-hour refunded amount (always `"0"`).
  #[inline]
  pub const fn refunded_24h(&self) -> Decimal {
    self.refunded_24h
  }
}

/// Single-sided trader open interest for one listing in USDC.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ListingOpenInterest {
  long_open_interest: Decimal,
  short_open_interest: Decimal,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl ListingOpenInterest {
  /// Long open interest in USDC (trader positions only).
  #[inline]
  pub const fn long_open_interest(&self) -> Decimal {
    self.long_open_interest
  }

  /// Short open interest in USDC (trader positions only).
  #[inline]
  pub const fn short_open_interest(&self) -> Decimal {
    self.short_open_interest
  }
}

/// Funding rate pair for a perpetual contract (`annualized_rate` and `interval_rate`).
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpetualFundingRate {
  annualized_rate: Decimal,
  interval_rate: Decimal,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl PerpetualFundingRate {
  /// Annualized funding rate (decimal fraction; positive means longs pay shorts).
  #[inline]
  pub const fn annualized_rate(&self) -> Decimal {
    self.annualized_rate
  }

  /// Funding rate applied for one funding interval.
  #[inline]
  pub const fn interval_rate(&self) -> Decimal {
    self.interval_rate
  }
}

/// Funding terms for a perpetual market listing.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpetualFunding {
  last: PerpetualFundingRate,
  next: Option<PerpetualFundingRate>,
  interval_seconds: u64,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_seconds")
  )]
  next_timestamp: Timestamp,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl PerpetualFunding {
  /// Current funding rate.
  #[inline]
  pub const fn last(&self) -> PerpetualFundingRate {
    self.last
  }

  /// Predicted funding rate for the next interval, if available.
  #[inline]
  pub const fn next(&self) -> Option<PerpetualFundingRate> {
    self.next
  }

  /// Funding interval duration in seconds.
  #[inline]
  pub const fn interval_seconds(&self) -> u64 {
    self.interval_seconds
  }

  /// Timestamp of the next funding payment.
  #[inline]
  pub const fn next_timestamp(&self) -> Timestamp {
    self.next_timestamp
  }
}

/// Separate long and short funding rates for a daily-funded swap market.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SwapFundingRate {
  annualized_long_rate: Decimal,
  annualized_short_rate: Decimal,
  interval_long_rate: Decimal,
  interval_short_rate: Decimal,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl SwapFundingRate {
  /// Annualized rate for long positions (positive means longs pay).
  #[inline]
  pub const fn annualized_long_rate(&self) -> Decimal {
    self.annualized_long_rate
  }

  /// Annualized rate for short positions (positive means shorts receive).
  #[inline]
  pub const fn annualized_short_rate(&self) -> Decimal {
    self.annualized_short_rate
  }

  /// Single-payment rate for long positions.
  #[inline]
  pub const fn interval_long_rate(&self) -> Decimal {
    self.interval_long_rate
  }

  /// Single-payment rate for short positions.
  #[inline]
  pub const fn interval_short_rate(&self) -> Decimal {
    self.interval_short_rate
  }
}

/// Funding terms for a swap market listing (one payment per trading day).
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SwapFunding {
  last: Option<SwapFundingRate>,
  next: Option<SwapFundingRate>,
  interval_seconds: u64,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::optional_timestamp_seconds")
  )]
  next_timestamp: Option<Timestamp>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl SwapFunding {
  /// Rates of the most recently applied funding payment, if paid in the past week.
  #[inline]
  pub const fn last(&self) -> Option<SwapFundingRate> {
    self.last
  }

  /// Rates of the upcoming funding payment, if already published.
  #[inline]
  pub const fn next(&self) -> Option<SwapFundingRate> {
    self.next
  }

  /// Funding interval in seconds (86,400 for daily swap funding).
  #[inline]
  pub const fn interval_seconds(&self) -> u64 {
    self.interval_seconds
  }

  /// Timestamp when [`next`](Self::next) applies (`None` when `next` is `None`).
  #[inline]
  pub const fn next_timestamp(&self) -> Option<Timestamp> {
    self.next_timestamp
  }
}

/// Funding structure attached to a [`MarketListing`], discriminated by perpetual vs swap shape.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum ListingFunding {
  /// Perpetual contract funding terms.
  Perpetual(PerpetualFunding),
  /// Swap contract funding terms.
  Swap(SwapFunding),
}

/// Two-sided indicative OLP RFQ bid/ask quote at a given notional tier.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct IndicativeQuote {
  bid: Decimal,
  ask: Decimal,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl IndicativeQuote {
  /// Indicative bid price in USDC.
  #[inline]
  pub const fn bid(&self) -> Decimal {
    self.bid
  }

  /// Indicative ask price in USDC.
  #[inline]
  pub const fn ask(&self) -> Decimal {
    self.ask
  }
}

/// Tiered indicative OLP quotes for a market listing.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct IndicativeQuotes {
  updated_at: Timestamp,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  base: Option<IndicativeQuote>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  size_1k: Option<IndicativeQuote>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  size_100k: Option<IndicativeQuote>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  size_1m: Option<IndicativeQuote>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl IndicativeQuotes {
  /// ISO-8601 timestamp when these indicative quotes were fetched.
  #[inline]
  pub const fn updated_at(&self) -> Timestamp {
    self.updated_at
  }

  /// Quote at the market's minimum order size.
  #[inline]
  pub const fn base(&self) -> Option<IndicativeQuote> {
    self.base
  }

  /// Quote at $1,000 notional.
  #[inline]
  pub const fn size_1k(&self) -> Option<IndicativeQuote> {
    self.size_1k
  }

  /// Quote at $100,000 notional.
  #[inline]
  pub const fn size_100k(&self) -> Option<IndicativeQuote> {
    self.size_100k
  }

  /// Quote at $1,000,000 notional (major and high-volume markets only).
  #[inline]
  pub const fn size_1m(&self) -> Option<IndicativeQuote> {
    self.size_1m
  }
}

/// Per-market statistics entry inside [`MarketStats`].
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketListing {
  ticker: Symbol,
  contract_type: ContractType,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  name: Option<SmolStr>,
  mark_price: Decimal,
  volume_24h: Decimal,
  open_interest: ListingOpenInterest,
  funding: Option<ListingFunding>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  base_spread_bps: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  quotes: Option<IndicativeQuotes>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl MarketListing {
  /// Market ticker suffixed with contract type (for example, `BTC-PERP` or `XAU-SWAP`).
  #[inline]
  pub const fn ticker(&self) -> &Symbol {
    &self.ticker
  }

  /// Contract category (`perpetual` or `swap`).
  #[inline]
  pub const fn contract_type(&self) -> ContractType {
    self.contract_type
  }

  /// Human-readable asset name, when available.
  #[inline]
  pub fn name(&self) -> Option<&str> {
    self.name.as_deref()
  }

  /// Current mark price in USDC.
  #[inline]
  pub const fn mark_price(&self) -> Decimal {
    self.mark_price
  }

  /// 24-hour trading volume in USDC.
  #[inline]
  pub const fn volume_24h(&self) -> Decimal {
    self.volume_24h
  }

  /// Single-sided trader open interest in USDC.
  #[inline]
  pub const fn open_interest(&self) -> ListingOpenInterest {
    self.open_interest
  }

  /// Current funding terms (`None` when unavailable for the market).
  #[inline]
  pub const fn funding(&self) -> Option<&ListingFunding> {
    self.funding.as_ref()
  }

  /// Bid/ask spread of the smallest quote in basis points of mark price, when available.
  #[inline]
  pub const fn base_spread_bps(&self) -> Option<Decimal> {
    self.base_spread_bps
  }

  /// Indicative tiered OLP quotes, omitted while a swap market is closed.
  #[inline]
  pub const fn quotes(&self) -> Option<&IndicativeQuotes> {
    self.quotes.as_ref()
  }
}

/// Platform-wide and per-listing market statistics returned by `GET /metadata/v2/stats`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketStats {
  total_volume_24h: Decimal,
  cumulative_volume: Decimal,
  tvl: Decimal,
  open_interest: Decimal,
  num_markets: u32,
  loss_refund: LossRefund,
  listings: std::vec::Vec<MarketListing>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl MarketStats {
  /// 24-hour trading volume across all markets, in USDC.
  #[inline]
  pub const fn total_volume_24h(&self) -> Decimal {
    self.total_volume_24h
  }

  /// Lifetime cumulative trading volume across all markets, in USDC.
  #[inline]
  pub const fn cumulative_volume(&self) -> Decimal {
    self.cumulative_volume
  }

  /// Total value locked across settlement pools and the OLP vault, in USDC.
  #[inline]
  pub const fn tvl(&self) -> Decimal {
    self.tvl
  }

  /// Double-sided platform open interest (trader plus OLP positions), in USDC.
  #[inline]
  pub const fn open_interest(&self) -> Decimal {
    self.open_interest
  }

  /// Total number of listed perpetual and swap markets.
  #[inline]
  pub const fn num_markets(&self) -> u32 {
    self.num_markets
  }

  /// Deprecated loss-refund metrics.
  #[inline]
  pub const fn loss_refund(&self) -> LossRefund {
    self.loss_refund
  }

  /// Per-listing market statistics.
  #[inline]
  pub fn listings(&self) -> &[MarketListing] {
    &self.listings
  }
}

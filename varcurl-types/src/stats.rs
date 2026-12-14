#[cfg(any(feature = "std", feature = "alloc"))]
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
#[cfg(any(feature = "std", feature = "alloc"))]
use smol_str::SmolStr;
use vitrina::View;

use crate::error::ParseContractTypeError;

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::{Decimal, Symbol};

/// Contract category reported in `GET /metadata/v2/stats` listings (`"perpetual"` or `"swap"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline), doc = "Returns the wire-format contract type string."),
  display,
  rename_all = "snake_case",
  is(attrs(inline)),
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ContractType {
  /// Perpetual futures contract (`"perpetual"`).
  Perpetual,
  /// Daily-funded swap contract (`"swap"`).
  Swap,
}

impl ContractType {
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LossRefund {
  /// Deprecated pool size (always `"0"`).
  pool_size: Decimal,
  /// Deprecated 24-hour refunded amount (always `"0"`).
  refunded_24h: Decimal,
}

/// Single-sided trader open interest for one listing in USDC.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ListingOpenInterest {
  /// Long open interest in USDC (trader positions only).
  long_open_interest: Decimal,
  /// Short open interest in USDC (trader positions only).
  short_open_interest: Decimal,
}

/// Funding rate pair for a perpetual contract (`annualized_rate` and `interval_rate`).
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpetualFundingRate {
  /// Annualized funding rate (decimal fraction; positive means longs pay shorts).
  annualized_rate: Decimal,
  /// Funding rate applied for one funding interval.
  interval_rate: Decimal,
}

/// Funding terms for a perpetual market listing.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpetualFunding {
  /// Current funding rate.
  last: PerpetualFundingRate,
  /// Predicted funding rate for the next interval, if available.
  next: Option<PerpetualFundingRate>,
  /// Funding interval duration in seconds.
  interval_seconds: u64,
  /// Timestamp of the next funding payment.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_seconds")
  )]
  next_timestamp: Timestamp,
}

/// Separate long and short funding rates for a daily-funded swap market.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SwapFundingRate {
  /// Annualized rate for long positions (positive means longs pay).
  annualized_long_rate: Decimal,
  /// Annualized rate for short positions (positive means shorts receive).
  annualized_short_rate: Decimal,
  /// Single-payment rate for long positions.
  interval_long_rate: Decimal,
  /// Single-payment rate for short positions.
  interval_short_rate: Decimal,
}

/// Funding terms for a swap market listing (one payment per trading day).
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SwapFunding {
  /// Rates of the most recently applied funding payment, if paid in the past week.
  last: Option<SwapFundingRate>,
  /// Rates of the upcoming funding payment, if already published.
  next: Option<SwapFundingRate>,
  /// Funding interval in seconds (86,400 for daily swap funding).
  interval_seconds: u64,
  /// Timestamp when [`next`](Self::next) applies (`None` when `next` is `None`).
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::optional_timestamp_seconds")
  )]
  next_timestamp: Option<Timestamp>,
}

/// Funding structure attached to a [`MarketListing`], discriminated by perpetual vs swap shape.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct IndicativeQuote {
  /// Indicative bid price in USDC.
  bid: Decimal,
  /// Indicative ask price in USDC.
  ask: Decimal,
}

/// Tiered indicative OLP quotes for a market listing.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct IndicativeQuotes {
  /// ISO-8601 timestamp when these indicative quotes were fetched.
  #[view(get(by = copy))]
  updated_at: Timestamp,
  /// Quote at the market's minimum order size.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  base: Option<IndicativeQuote>,
  /// Quote at $1,000 notional.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  size_1k: Option<IndicativeQuote>,
  /// Quote at $100,000 notional.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  size_100k: Option<IndicativeQuote>,
  /// Quote at $1,000,000 notional (major and high-volume markets only).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  size_1m: Option<IndicativeQuote>,
}

/// Per-market statistics entry inside [`MarketStats`].
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketListing {
  /// Market ticker suffixed with contract type (for example, `BTC-PERP` or `XAU-SWAP`).
  ticker: Symbol,
  /// Contract category (`perpetual` or `swap`).
  contract_type: ContractType,
  /// Human-readable asset name, when available.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  name: Option<SmolStr>,
  /// Current mark price in USDC.
  mark_price: Decimal,
  /// 24-hour trading volume in USDC.
  volume_24h: Decimal,
  /// Single-sided trader open interest in USDC.
  open_interest: ListingOpenInterest,
  /// Current funding terms (`None` when unavailable for the market).
  funding: Option<ListingFunding>,
  /// Bid/ask spread of the smallest quote in basis points of mark price, when available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  base_spread_bps: Option<Decimal>,
  /// Indicative tiered OLP quotes, omitted while a swap market is closed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  quotes: Option<IndicativeQuotes>,
}

/// Platform-wide and per-listing market statistics returned by `GET /metadata/v2/stats`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketStats {
  /// 24-hour trading volume across all markets, in USDC.
  total_volume_24h: Decimal,
  /// Lifetime cumulative trading volume across all markets, in USDC.
  cumulative_volume: Decimal,
  /// Total value locked across settlement pools and the OLP vault, in USDC.
  tvl: Decimal,
  /// Double-sided platform open interest (trader plus OLP positions), in USDC.
  open_interest: Decimal,
  /// Total number of listed perpetual and swap markets.
  num_markets: u32,
  /// Deprecated loss-refund metrics.
  loss_refund: LossRefund,
  /// Per-listing market statistics.
  listings: std::vec::Vec<MarketListing>,
}

use core::{fmt, str::FromStr};

#[cfg(any(feature = "std", feature = "alloc"))]
use derive_more::{Display, From};
#[cfg(any(feature = "std", feature = "alloc"))]
use jiff::Timestamp;
#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
use serde::{Deserialize, Serialize};
#[cfg(any(feature = "std", feature = "alloc"))]
use smol_str::SmolStr;
use vitrina::View;

use crate::{Decimal, error::ParseTriggerOrderSizeError};

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::{ChildOrderSize, ClientOrderId, Cursor, OrderId, Side, Symbol, TriggerBy};

/// Size specification for a standalone take-profit or stop-loss order.
///
/// Accepts either a positive fixed decimal size in underlying units or `"position"` to close the
/// full open position when the order triggers.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(
  view = copy,
  is(attrs(inline)),
  unwrap(attrs(inline)),
  try_unwrap(attrs(inline)),
)]
pub enum TriggerOrderSize {
  /// Fixed size in underlying-asset units.
  Fixed(Decimal),
  /// Close the full position size when triggered (`"position"`).
  Position,
}

impl From<Decimal> for TriggerOrderSize {
  #[inline]
  fn from(size: Decimal) -> Self {
    Self::Fixed(size)
  }
}

impl fmt::Display for TriggerOrderSize {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Fixed(d) => d.fmt(f),
      Self::Position => f.write_str("position"),
    }
  }
}

impl FromStr for TriggerOrderSize {
  type Err = ParseTriggerOrderSizeError;

  #[inline]
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    if s == "position" {
      Ok(Self::Position)
    } else {
      Decimal::from_str(s)
        .map(Self::Fixed)
        .map_err(ParseTriggerOrderSizeError)
    }
  }
}

impl TryFrom<&str> for TriggerOrderSize {
  type Error = ParseTriggerOrderSizeError;

  #[inline]
  fn try_from(s: &str) -> Result<Self, Self::Error> {
    s.parse()
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, Visitor},
  };

  impl Serialize for TriggerOrderSize {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Fixed(d) => d.serialize(serializer),
        Self::Position => serializer.serialize_str("position"),
      }
    }
  }

  impl<'de> Deserialize<'de> for TriggerOrderSize {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct TriggerOrderSizeVisitor;

      impl Visitor<'_> for TriggerOrderSizeVisitor {
        type Value = TriggerOrderSize;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a decimal string or `\"position\"`")
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
          E: Error,
        {
          TriggerOrderSize::from_str(value).map_err(Error::custom)
        }
      }

      deserializer.deserialize_str(TriggerOrderSizeVisitor)
    }
  }
};

/// Order kind returned in [`Order::order_type`].
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum OrderType {
  /// Immediate market order (`"market"`).
  Market,
  /// Resting limit order (`"limit"`).
  Limit,
  /// Take-profit trigger order (`"take_profit"`).
  TakeProfit,
  /// Stop-loss trigger order (`"stop_loss"`).
  StopLoss,
  /// Stop-limit order (placed via web app, returned on read endpoints, `"stop_limit"`).
  StopLimit,
  /// An order type string not yet explicitly modeled by this crate.
  Other(SmolStr),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl OrderType {
  /// Returns the wire-format order type string.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Market => "market",
      Self::Limit => "limit",
      Self::TakeProfit => "take_profit",
      Self::StopLoss => "stop_loss",
      Self::StopLimit => "stop_limit",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "market" => Self::Market,
      "limit" => Self::Limit,
      "take_profit" => Self::TakeProfit,
      "stop_loss" => Self::StopLoss,
      "stop_limit" => Self::StopLimit,
      _ => Self::Other(src.into()),
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(OrderType, "an order type");

/// Current execution lifecycle status returned in [`Order::status`].
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum OrderStatus {
  /// Execution pending or in progress via OLP RFQ; cannot be canceled (`"queued"`).
  Queued,
  /// Limit order waiting for price to cross its limit price (`"open"`).
  Open,
  /// Take-profit, stop-loss, or stop-limit waiting for trigger (`"untriggered"`).
  Untriggered,
  /// Order filled in full (`"filled"`).
  Filled,
  /// Order rejected during execution (`"rejected"`).
  Rejected,
  /// Order canceled before execution (`"canceled"`).
  Canceled,
  /// An order status string not yet explicitly modeled by this crate.
  Other(SmolStr),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl OrderStatus {
  /// Returns the wire-format order status string.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Queued => "queued",
      Self::Open => "open",
      Self::Untriggered => "untriggered",
      Self::Filled => "filled",
      Self::Rejected => "rejected",
      Self::Canceled => "canceled",
      Self::Other(s) => s.as_str(),
    }
  }

  /// Returns `true` if the order is still live (`queued`, `open`, or `untriggered`).
  #[inline]
  pub const fn is_active(&self) -> bool {
    matches!(self, Self::Queued | Self::Open | Self::Untriggered)
  }

  /// Returns `true` if the order has reached a terminal state (`filled`, `rejected`, or `canceled`).
  #[inline]
  pub const fn is_terminal(&self) -> bool {
    matches!(self, Self::Filled | Self::Rejected | Self::Canceled)
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "queued" => Self::Queued,
      "open" => Self::Open,
      "untriggered" => Self::Untriggered,
      "filled" => Self::Filled,
      "rejected" => Self::Rejected,
      "canceled" => Self::Canceled,
      _ => Self::Other(src.into()),
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(OrderStatus, "an order status");

/// Account notional limit category reported inside [`RejectDetail`].
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum AccountLimit {
  /// Sum of absolute notionals across all positions after the order (`"gross_notional"`).
  GrossNotional,
  /// Long notional minus short notional after the order (`"net_notional"`).
  NetNotional,
  /// Notional of the order itself against the account's market limit (`"market_notional"`).
  MarketNotional,
  /// Resulting market position notional against the margin tier cap (`"leverage_tier_notional"`).
  LeverageTierNotional,
  /// An account limit name not yet explicitly modeled by this crate.
  Other(SmolStr),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl AccountLimit {
  /// Returns the wire-format account limit string.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::GrossNotional => "gross_notional",
      Self::NetNotional => "net_notional",
      Self::MarketNotional => "market_notional",
      Self::LeverageTierNotional => "leverage_tier_notional",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "gross_notional" => Self::GrossNotional,
      "net_notional" => Self::NetNotional,
      "market_notional" => Self::MarketNotional,
      "leverage_tier_notional" => Self::LeverageTierNotional,
      _ => Self::Other(src.into()),
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(AccountLimit, "an account limit kind");

/// Reason an order was rejected during execution (`status == "rejected"`).
///
/// Distinct from HTTP [`ErrorCode`](crate::error::ErrorCode) even where variant names overlap.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum RejectReason {
  /// Fill price exceeded the order's `max_slippage` (`"slippage_exceeded"`).
  SlippageExceeded,
  /// Account lacked sufficient margin for the fill (`"insufficient_margin"`).
  InsufficientMargin,
  /// Reduce-only order would have increased the position (`"reduce_only_violated"`).
  ReduceOnlyViolated,
  /// Order failed execution-time validation (`"invalid_order"`).
  InvalidOrder,
  /// Liquidity provider declined the order or quote expired (`"quote_unavailable"`).
  QuoteUnavailable,
  /// On-chain trade settlement failed (`"settlement_failed"`).
  SettlementFailed,
  /// Fill would exceed an account notional limit (`"account_limit_exceeded"`).
  AccountLimitExceeded,
  /// Fill would exceed the market leverage limit (`"leverage_limit_exceeded"`).
  LeverageLimitExceeded,
  /// Fill would exceed a market risk limit (`"market_limit_exceeded"`).
  MarketLimitExceeded,
  /// Quote deviated too far from mark price or crossed limit wrong side (`"price_check_failed"`).
  PriceCheckFailed,
  /// Trading was disabled (`"trading_disabled"`).
  TradingDisabled,
  /// Market closed or halted before fill (`"market_not_trading"`).
  MarketNotTrading,
  /// Internal server error during execution (`"internal_error"`).
  InternalError,
  /// A rejection reason string not yet explicitly modeled by this crate.
  Other(SmolStr),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl RejectReason {
  /// Returns the wire-format reject reason string.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::SlippageExceeded => "slippage_exceeded",
      Self::InsufficientMargin => "insufficient_margin",
      Self::ReduceOnlyViolated => "reduce_only_violated",
      Self::InvalidOrder => "invalid_order",
      Self::QuoteUnavailable => "quote_unavailable",
      Self::SettlementFailed => "settlement_failed",
      Self::AccountLimitExceeded => "account_limit_exceeded",
      Self::LeverageLimitExceeded => "leverage_limit_exceeded",
      Self::MarketLimitExceeded => "market_limit_exceeded",
      Self::PriceCheckFailed => "price_check_failed",
      Self::TradingDisabled => "trading_disabled",
      Self::MarketNotTrading => "market_not_trading",
      Self::InternalError => "internal_error",
      Self::Other(s) => s.as_str(),
    }
  }

  pub(crate) fn from_known_str(s: &str) -> Option<Self> {
    match s {
      "slippage_exceeded" => Some(Self::SlippageExceeded),
      "insufficient_margin" => Some(Self::InsufficientMargin),
      "reduce_only_violated" => Some(Self::ReduceOnlyViolated),
      "invalid_order" => Some(Self::InvalidOrder),
      "quote_unavailable" => Some(Self::QuoteUnavailable),
      "settlement_failed" => Some(Self::SettlementFailed),
      "account_limit_exceeded" => Some(Self::AccountLimitExceeded),
      "leverage_limit_exceeded" => Some(Self::LeverageLimitExceeded),
      "market_limit_exceeded" => Some(Self::MarketLimitExceeded),
      "price_check_failed" => Some(Self::PriceCheckFailed),
      "trading_disabled" => Some(Self::TradingDisabled),
      "market_not_trading" => Some(Self::MarketNotTrading),
      "internal_error" => Some(Self::InternalError),
      _ => None,
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    Self::from_known_str(src.as_ref()).unwrap_or_else(|| Self::Other(src.into()))
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(RejectReason, "an order rejection reason");

/// Reason an order was canceled (`status == "canceled"`).
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum CancelReason {
  /// Account canceled the order (`"user_canceled"`).
  UserCanceled,
  /// Attached TP/SL canceled because its parent order was canceled (`"parent_canceled"`).
  ParentCanceled,
  /// Attached TP/SL canceled because its parent order was rejected (`"parent_rejected"`).
  ParentRejected,
  /// Reduce-only order canceled with no remaining position (`"no_position_to_reduce"`).
  NoPositionToReduce,
  /// Reduce-only order canceled because side would increase position (`"reduce_only_wrong_side"`).
  ReduceOnlyWrongSide,
  /// Reduce-only order canceled because size exceeded remaining position (`"reduce_only_exceeds_position"`).
  ReduceOnlyExceedsPosition,
  /// Order canceled because its market was delisted (`"market_delisted"`).
  MarketDelisted,
  /// System canceled the order (`"system_canceled"`).
  SystemCanceled,
  /// A cancellation reason string not yet explicitly modeled by this crate.
  Other(SmolStr),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl CancelReason {
  /// Returns the wire-format cancel reason string.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::UserCanceled => "user_canceled",
      Self::ParentCanceled => "parent_canceled",
      Self::ParentRejected => "parent_rejected",
      Self::NoPositionToReduce => "no_position_to_reduce",
      Self::ReduceOnlyWrongSide => "reduce_only_wrong_side",
      Self::ReduceOnlyExceedsPosition => "reduce_only_exceeds_position",
      Self::MarketDelisted => "market_delisted",
      Self::SystemCanceled => "system_canceled",
      Self::Other(s) => s.as_str(),
    }
  }

  pub(crate) fn from_known_str(s: &str) -> Option<Self> {
    match s {
      "user_canceled" => Some(Self::UserCanceled),
      "parent_canceled" => Some(Self::ParentCanceled),
      "parent_rejected" => Some(Self::ParentRejected),
      "no_position_to_reduce" => Some(Self::NoPositionToReduce),
      "reduce_only_wrong_side" => Some(Self::ReduceOnlyWrongSide),
      "reduce_only_exceeds_position" => Some(Self::ReduceOnlyExceedsPosition),
      "market_delisted" => Some(Self::MarketDelisted),
      "system_canceled" => Some(Self::SystemCanceled),
      _ => None,
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    Self::from_known_str(src.as_ref()).unwrap_or_else(|| Self::Other(src.into()))
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(CancelReason, "an order cancellation reason");

/// Reason attached to a rejected or canceled [`Order`].
///
/// [`RejectReason`] and [`CancelReason`] have completely disjoint wire vocabularies.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum OrderReason {
  /// Execution rejection reason (`status == "rejected"`).
  Reject(RejectReason),
  /// Cancellation reason (`status == "canceled"`).
  Cancel(CancelReason),
  /// A reason string not yet explicitly modeled by this crate.
  Other(SmolStr),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl OrderReason {
  /// Returns the wire-format reason string.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Reject(r) => r.as_str(),
      Self::Cancel(c) => c.as_str(),
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    if let Some(reject) = RejectReason::from_known_str(src.as_ref()) {
      Self::Reject(reject)
    } else if let Some(cancel) = CancelReason::from_known_str(src.as_ref()) {
      Self::Cancel(cancel)
    } else {
      Self::Other(src.into())
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(OrderReason, "an order rejection or cancellation reason");

/// Account notional limit details reported when an order is rejected for exceeding a limit.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RejectDetail {
  /// Which account notional limit was exceeded.
  limit: AccountLimit,
  /// Maximum permitted notional amount, in USDC.
  max: Decimal,
  /// Notional amount the order would have produced, in USDC.
  value: Decimal,
}

/// Order record returned across `POST /v1/orders`, `GET /v1/orders`, `GET /v1/orders/{order_id}`,
/// `GET /v1/orders/history`, `DELETE /v1/orders`, `DELETE /v1/orders/batch`, and [`ErrorBody`](crate::error::ErrorBody).
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Order {
  /// Server-assigned order UUID.
  order_id: OrderId,
  /// Client-supplied order identifier (`None` when omitted or on attached child orders).
  client_order_id: Option<ClientOrderId>,
  /// Parent order UUID for an attached take-profit or stop-loss order (`None` for standalone).
  parent_order_id: Option<OrderId>,
  /// Instrument symbol (retained after delisting; `None` if unidentifiable or unsupported).
  symbol: Option<Symbol>,
  /// Order side (`buy` or `sell`).
  side: Side,
  /// Order size in underlying units (`None` for untriggered position-sized TP/SL orders).
  size: Option<Decimal>,
  /// Whether this order may only reduce an existing position.
  reduce_only: bool,
  /// Maximum allowed slippage fraction from mark price (`None` for no user-defined limit).
  max_slippage: Option<Decimal>,
  /// Timestamp when the order was placed.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  created_at: Timestamp,
  /// Order type (`market`, `limit`, `take_profit`, `stop_loss`, or `stop_limit`).
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  order_type: OrderType,
  /// Current order status.
  status: OrderStatus,
  /// Limit price in USDC (present for `limit` and `stop_limit` orders).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  price: Option<Decimal>,
  /// Trigger price in USDC (present for `take_profit`, `stop_loss`, and `stop_limit` orders).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trigger_price: Option<Decimal>,
  /// Trigger price source (`mark` or `quote`; present for non-market orders).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trigger_by: Option<TriggerBy>,
  /// Execution fill price in USDC (present when `status` is `filled`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  fill_price: Option<Decimal>,
  /// Rejection or cancellation reason (present when `status` is `rejected` or `canceled`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  reason: Option<OrderReason>,
  /// Account limit details when rejected due to an account notional cap.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  detail: Option<RejectDetail>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl Order {
  /// Returns the [`RejectReason`] when [`reason`](Self::reason) is [`OrderReason::Reject`].
  #[inline]
  pub fn reject_reason(&self) -> Option<&RejectReason> {
    self
      .reason
      .as_ref()
      .and_then(|r| r.try_unwrap_reject_ref().ok())
  }

  /// Returns the [`CancelReason`] when [`reason`](Self::reason) is [`OrderReason::Cancel`].
  #[inline]
  pub fn cancel_reason(&self) -> Option<&CancelReason> {
    self
      .reason
      .as_ref()
      .and_then(|r| r.try_unwrap_cancel_ref().ok())
  }
}

/// Response body returned by `POST /v1/orders` (`202 Accepted`).
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PlacedOrders {
  /// Parent order followed by any attached take-profit and stop-loss orders.
  #[view(into(attrs(inline)))]
  placed: std::vec::Vec<Order>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl PlacedOrders {
  /// Number of placed orders (parent plus attached children).
  #[inline]
  pub const fn len(&self) -> usize {
    self.placed.len()
  }

  /// Returns `true` if the response contains no orders.
  #[inline]
  pub const fn is_empty(&self) -> bool {
    self.placed.is_empty()
  }
}

/// Response body returned by `DELETE /v1/orders/batch`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CanceledOrders {
  /// Every order canceled by the batch request.
  #[view(into(attrs(inline)))]
  canceled: std::vec::Vec<Order>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl CanceledOrders {
  /// Number of canceled orders.
  #[inline]
  pub const fn len(&self) -> usize {
    self.canceled.len()
  }

  /// Returns `true` if no orders were canceled.
  #[inline]
  pub const fn is_empty(&self) -> bool {
    self.canceled.is_empty()
  }
}

/// Take-profit or stop-loss child order attached to a market or limit order.
///
/// The side is implicitly opposite the parent order and `reduce_only` is implicitly `true`.
/// `max_slippage` is required on the wire and serializes as explicit `null` when `None`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(
    const,
    attrs(inline),
    doc = "Creates an attached TP/SL child order specification.",
  ),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ChildOrderBody {
  /// Trigger price in USDC.
  trigger_price: Decimal,
  /// Trigger price source (`mark` or `quote`).
  trigger_by: TriggerBy,
  /// Maximum slippage fraction (`None` serializes as JSON `null` for no user-defined cap).
  max_slippage: Option<Decimal>,
  /// Optional child sizing mode (`None` defaults to `parent` on the server).
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(const, attrs(inline)),
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  size: Option<ChildOrderSize>,
}

/// Request payload for placing a market order via `POST /v1/orders`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(
    attrs(inline),
    doc = "Creates a market order request with its four required fields.",
  ),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PlaceMarketOrder {
  /// Target instrument symbol.
  #[view(new(into))]
  symbol: Symbol,
  /// Order side.
  side: Side,
  /// Order size in underlying units.
  size: Decimal,
  /// Maximum allowed slippage fraction from mark price (`0 < max_slippage <= 1`).
  max_slippage: Decimal,
  /// Optional reduce-only flag (`None` defaults to `false` on the server).
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(attrs(inline)),
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  reduce_only: Option<bool>,
  /// Optional client order identifier.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(attrs(inline)),
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  client_order_id: Option<ClientOrderId>,
  /// Optional attached take-profit child order.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(attrs(inline)),
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  take_profit: Option<ChildOrderBody>,
  /// Optional attached stop-loss child order.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(attrs(inline)),
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  stop_loss: Option<ChildOrderBody>,
}

/// Request payload for placing a limit order via `POST /v1/orders`.
///
/// `max_slippage` is required on the wire and serializes as explicit `null` when `None`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(
    attrs(inline),
    doc = "Creates a limit order request with its six required fields.",
  ),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PlaceLimitOrder {
  /// Target instrument symbol.
  #[view(new(into))]
  symbol: Symbol,
  /// Order side.
  side: Side,
  /// Order size in underlying units.
  size: Decimal,
  /// Limit price in USDC.
  price: Decimal,
  /// Trigger price source (`mark` or `quote`).
  trigger_by: TriggerBy,
  /// Maximum allowed slippage fraction (`None` serializes as JSON `null`).
  max_slippage: Option<Decimal>,
  /// Optional reduce-only flag.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(attrs(inline)),
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  reduce_only: Option<bool>,
  /// Optional client order identifier.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(attrs(inline)),
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  client_order_id: Option<ClientOrderId>,
  /// Optional attached take-profit child order.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(attrs(inline)),
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  take_profit: Option<ChildOrderBody>,
  /// Optional attached stop-loss child order.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(attrs(inline)),
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  stop_loss: Option<ChildOrderBody>,
}

/// Request payload for placing a standalone take-profit order via `POST /v1/orders`.
///
/// Standalone take-profit orders are always reduce-only and do not accept `reduce_only`,
/// `take_profit`, or `stop_loss` fields. `max_slippage` serializes as explicit `null` when `None`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(
    attrs(inline),
    doc = "Creates a standalone take-profit order request with its six required fields.",
  ),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PlaceTakeProfitOrder {
  /// Target instrument symbol.
  #[view(new(into))]
  symbol: Symbol,
  /// Order side (must reduce an existing position).
  side: Side,
  /// Fixed size in underlying units or `"position"`.
  #[view(new(into))]
  size: TriggerOrderSize,
  /// Trigger price in USDC.
  trigger_price: Decimal,
  /// Trigger price source (`mark` or `quote`).
  trigger_by: TriggerBy,
  /// Maximum allowed slippage fraction (`None` serializes as JSON `null`).
  max_slippage: Option<Decimal>,
  /// Optional client order identifier.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(attrs(inline)),
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  client_order_id: Option<ClientOrderId>,
}

/// Request payload for placing a standalone stop-loss order via `POST /v1/orders`.
///
/// Standalone stop-loss orders are always reduce-only and do not accept `reduce_only`,
/// `take_profit`, or `stop_loss` fields. `max_slippage` serializes as explicit `null` when `None`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(
    attrs(inline),
    doc = "Creates a standalone stop-loss order request with its six required fields.",
  ),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PlaceStopLossOrder {
  /// Target instrument symbol.
  #[view(new(into))]
  symbol: Symbol,
  /// Order side (must reduce an existing position).
  side: Side,
  /// Fixed size in underlying units or `"position"`.
  #[view(new(into))]
  size: TriggerOrderSize,
  /// Trigger price in USDC.
  trigger_price: Decimal,
  /// Trigger price source (`mark` or `quote`).
  trigger_by: TriggerBy,
  /// Maximum allowed slippage fraction (`None` serializes as JSON `null`).
  max_slippage: Option<Decimal>,
  /// Optional client order identifier.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(attrs(inline)),
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  client_order_id: Option<ClientOrderId>,
}

/// Tagged request body for `POST /v1/orders` (`type`: `market`, `limit`, `take_profit`, `stop_loss`).
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "type", rename_all = "snake_case"))]
pub enum PlaceOrderBody {
  /// Immediate market order (`"type": "market"`).
  Market(PlaceMarketOrder),
  /// Resting limit order (`"type": "limit"`).
  Limit(PlaceLimitOrder),
  /// Standalone take-profit order (`"type": "take_profit"`).
  TakeProfit(PlaceTakeProfitOrder),
  /// Standalone stop-loss order (`"type": "stop_loss"`).
  StopLoss(PlaceStopLossOrder),
}

/// Query filter for `GET /v1/orders`.
///
/// Encodes the API invariant that `symbol` and `client_order_id` cannot be combined.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
pub enum ListOrdersQuery {
  /// List all active (`queued`, `open`, `untriggered`) orders across every market.
  #[default]
  All,
  /// List active orders on one instrument (`?symbol=...`).
  Symbol(Symbol),
  /// Look up the single order with this client identifier in any status (`?client_order_id=...`).
  ClientOrderId(ClientOrderId),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl From<Symbol> for ListOrdersQuery {
  #[inline]
  fn from(symbol: Symbol) -> Self {
    Self::Symbol(symbol)
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl From<ClientOrderId> for ListOrdersQuery {
  #[inline]
  fn from(id: ClientOrderId) -> Self {
    Self::ClientOrderId(id)
  }
}

/// Target selector for `DELETE /v1/orders`.
///
/// Encodes the API invariant that exactly one of `order_id` or `client_order_id` must be sent.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
pub enum CancelOrderTarget {
  /// Cancel by server-assigned UUID (`?order_id=...`).
  OrderId(OrderId),
  /// Cancel by client order identifier (`?client_order_id=...`).
  ClientOrderId(ClientOrderId),
}

/// Target selector for `DELETE /v1/orders/batch`.
///
/// Encodes the API invariant that exactly one of `all=true` or `symbol` must be sent.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
pub enum CancelOrdersTarget {
  /// Cancel all cancelable orders on every instrument (`?all=true`).
  All,
  /// Cancel all cancelable orders on one instrument (`?symbol=...`).
  Symbol(Symbol),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl From<Symbol> for CancelOrdersTarget {
  #[inline]
  fn from(symbol: Symbol) -> Self {
    Self::Symbol(symbol)
  }
}

/// Pagination and filter query parameters for `GET /v1/orders/history` and `GET /v1/fills`.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(
    const,
    attrs(inline),
    doc = "Creates an empty query with no filters or cursor.",
  ),
  default,
  get(const, attrs(inline))
)]
pub struct HistoryQuery {
  /// Optional instrument filter.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(into, attrs(inline)),
  )]
  symbol: Option<Symbol>,
  /// Optional inclusive lower timestamp bound.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    get(by = copy),
    with(attrs(inline)),
  )]
  start: Option<Timestamp>,
  /// Optional inclusive upper timestamp bound.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    get(by = copy),
    with(attrs(inline)),
  )]
  end: Option<Timestamp>,
  /// Optional page size limit.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(attrs(inline)),
  )]
  limit: Option<u16>,
  /// Optional pagination cursor.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(into, attrs(inline)),
  )]
  cursor: Option<Cursor>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl HistoryQuery {
  /// Server default page size (`100`).
  pub const DEFAULT_LIMIT: u16 = 100;
  /// Minimum allowed page size (`1`).
  pub const MIN_LIMIT: u16 = 1;
  /// Maximum allowed page size (`500`).
  pub const MAX_LIMIT: u16 = 500;
}

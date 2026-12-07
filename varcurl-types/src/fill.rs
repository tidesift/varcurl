use derive_more::{Display, IsVariant, TryUnwrap, Unwrap};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{ClientOrderId, Decimal, OrderId, Side, Symbol, TradeId};

/// Origin of a confirmed fill returned in [`Fill::trade_type`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap, Display)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum TradeType {
  /// Standard order execution (`"trade"`).
  Trade,
  /// Position settled at instrument expiry (`"settlement"`).
  Settlement,
  /// Position closed due to market delisting (`"settlement_market_delisted"`).
  SettlementMarketDelisted,
  /// Position closed by liquidation (`"liquidation"`).
  Liquidation,
  /// A trade type string not yet explicitly modeled by this crate.
  Other(SmolStr),
}

impl TradeType {
  /// Returns the wire-format trade type string.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Trade => "trade",
      Self::Settlement => "settlement",
      Self::SettlementMarketDelisted => "settlement_market_delisted",
      Self::Liquidation => "liquidation",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "trade" => Self::Trade,
      "settlement" => Self::Settlement,
      "settlement_market_delisted" => Self::SettlementMarketDelisted,
      "liquidation" => Self::Liquidation,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(TradeType, "a trade origin type");

/// Confirmed trade returned in `GET /v1/fills`.
///
/// Notional value is `size * price`. Variational Omni charges zero trading fees.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Fill {
  trade_id: TradeId,
  order_id: Option<OrderId>,
  client_order_id: Option<ClientOrderId>,
  symbol: Option<Symbol>,
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  trade_type: TradeType,
  side: Side,
  size: Decimal,
  price: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  created_at: Timestamp,
}

impl Fill {
  /// Server-assigned unique trade identifier.
  #[inline]
  pub const fn trade_id(&self) -> TradeId {
    self.trade_id
  }

  /// Order identifier that produced this fill (`None` for liquidations or non-order settlements).
  #[inline]
  pub const fn order_id(&self) -> Option<OrderId> {
    self.order_id
  }

  /// Client order identifier if supplied on the originating order.
  #[inline]
  pub fn client_order_id(&self) -> Option<&ClientOrderId> {
    self.client_order_id.as_ref()
  }

  /// Instrument symbol (retained after delisting; `None` if unidentifiable or unsupported).
  #[inline]
  pub fn symbol(&self) -> Option<&Symbol> {
    self.symbol.as_ref()
  }

  /// Origin of this trade (`trade`, `liquidation`, `settlement`, or `settlement_market_delisted`).
  #[inline]
  pub const fn trade_type(&self) -> &TradeType {
    &self.trade_type
  }

  /// Side of the trade (`buy` or `sell`).
  #[inline]
  pub const fn side(&self) -> Side {
    self.side
  }

  /// Size of the trade in underlying-asset units.
  #[inline]
  pub const fn size(&self) -> Decimal {
    self.size
  }

  /// Execution price in USDC.
  #[inline]
  pub const fn price(&self) -> Decimal {
    self.price
  }

  /// Trade confirmation timestamp.
  #[inline]
  pub const fn created_at(&self) -> Timestamp {
    self.created_at
  }
}

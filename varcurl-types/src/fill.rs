use derive_more::Display;
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use vitrina::View;

use crate::{ClientOrderId, Decimal, OrderId, Side, Symbol, TradeId};

/// Origin of a confirmed fill returned in [`Fill::trade_type`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Fill {
  /// Server-assigned unique trade identifier.
  trade_id: TradeId,
  /// Order identifier that produced this fill (`None` for liquidations or non-order settlements).
  order_id: Option<OrderId>,
  /// Client order identifier if supplied on the originating order.
  client_order_id: Option<ClientOrderId>,
  /// Instrument symbol (retained after delisting; `None` if unidentifiable or unsupported).
  symbol: Option<Symbol>,
  /// Origin of this trade (`trade`, `liquidation`, `settlement`, or `settlement_market_delisted`).
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  trade_type: TradeType,
  /// Side of the trade (`buy` or `sell`).
  side: Side,
  /// Size of the trade in underlying-asset units.
  size: Decimal,
  /// Execution price in USDC.
  price: Decimal,
  /// Trade confirmation timestamp.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  created_at: Timestamp,
}

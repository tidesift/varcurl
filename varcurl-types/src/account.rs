use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{Decimal, MarginMode, Symbol};

/// Balances and margin usage for collateral shared across cross-margin positions.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CrossSummary {
  /// Cross collateral plus unrealized PnL on cross-margin positions, in USDC.
  balance: Decimal,
  /// Initial margin required for open cross-margin positions, in USDC.
  initial_margin: Decimal,
  /// Maintenance margin required to keep cross-margin positions open, in USDC.
  maintenance_margin: Decimal,
  /// Collateral available for new cross-margin exposure, in USDC (negative indicates shortfall).
  available: Decimal,
}

/// Collateral, balance, and margin usage for a single isolated-margin market.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct IsolatedSummary {
  /// Instrument symbol for this isolated margin allocation.
  symbol: Symbol,
  /// Collateral allocated to this isolated market, in USDC.
  allocated: Decimal,
  /// Allocated collateral plus the isolated position's unrealized PnL, in USDC.
  balance: Decimal,
  /// Initial margin required for this isolated market, in USDC.
  initial_margin: Decimal,
  /// Maintenance margin required for this isolated market, in USDC.
  maintenance_margin: Decimal,
  /// Collateral available for new exposure in this isolated market, in USDC.
  available: Decimal,
}

/// Account equity and margin summary returned by `GET /v1/account`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Account {
  /// Total account equity (collateral plus unrealized PnL at current mark prices), in USDC.
  equity: Decimal,
  /// Total unrealized profit or loss across all open positions, in USDC.
  unrealized_pnl: Decimal,
  /// Total initial margin required across all open positions, in USDC.
  initial_margin: Decimal,
  /// Total maintenance margin required across all open positions, in USDC.
  maintenance_margin: Decimal,
  /// Cross-margin balance and margin summary.
  cross: CrossSummary,
  /// Per-market summaries for every market with allocated isolated collateral.
  isolated: std::vec::Vec<IsolatedSummary>,
}

/// Caller's position on a single market returned by `GET /v1/positions` and
/// `GET /v1/positions/{symbol}`.
///
/// `GET /v1/positions/{symbol}` returns a position with zero [`size`](Self::size) when flat,
/// with open-position fields set to `None`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Position {
  /// Instrument symbol.
  symbol: Symbol,
  /// Signed position size in underlying units (`> 0` long, `< 0` short, `0` flat).
  size: Decimal,
  /// Unrealized profit or loss at the current mark price, in USDC.
  unrealized_pnl: Decimal,
  /// Net realized profit or loss over the position's lifetime (including funding), in USDC.
  realized_pnl: Decimal,
  /// Net funding over the position's lifetime, in USDC (positive received, negative paid).
  cum_funding: Decimal,
  /// Initial margin required for this position, in USDC.
  initial_margin: Decimal,
  /// Maintenance margin required to keep this position open, in USDC.
  maintenance_margin: Decimal,
  /// Margin mode for this market (`cross` or `isolated`).
  margin_mode: MarginMode,
  /// Average entry price in USDC per underlying unit (`None` when flat).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  entry_price: Option<Decimal>,
  /// Current mark price in USDC per underlying unit (`None` when flat and unquoted).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_price: Option<Decimal>,
  /// Estimated liquidation mark price in USDC (`None` when flat or overcollateralized).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidation_price: Option<Decimal>,
  /// Configured leverage multiplier for this market (for example, `10` for 10x).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  leverage: Option<Decimal>,
  /// Collateral allocated to this market in USDC (`None` for cross-margin positions).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  isolated_margin: Option<Decimal>,
  /// Timestamp when the position was opened (`None` when flat).
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_timestamp_millis"
    )
  )]
  opened_at: Option<Timestamp>,
  /// Timestamp when the position was last updated (`None` when flat).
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

impl Position {
  /// Returns `true` if there is no open position (`size == 0`).
  #[inline]
  pub const fn is_flat(&self) -> bool {
    self.size.is_zero()
  }

  /// Returns `true` if this is a long position (`size > 0`).
  #[inline]
  pub const fn is_long(&self) -> bool {
    self.size.is_positive()
  }

  /// Returns `true` if this is a short position (`size < 0`).
  #[inline]
  pub const fn is_short(&self) -> bool {
    self.size.is_negative()
  }
}

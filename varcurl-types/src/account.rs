use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::{Decimal, MarginMode, Symbol};

/// Balances and margin usage for collateral shared across cross-margin positions.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CrossSummary {
  balance: Decimal,
  initial_margin: Decimal,
  maintenance_margin: Decimal,
  available: Decimal,
}

impl CrossSummary {
  /// Cross collateral plus unrealized PnL on cross-margin positions, in USDC.
  #[inline]
  pub const fn balance(&self) -> Decimal {
    self.balance
  }

  /// Initial margin required for open cross-margin positions, in USDC.
  #[inline]
  pub const fn initial_margin(&self) -> Decimal {
    self.initial_margin
  }

  /// Maintenance margin required to keep cross-margin positions open, in USDC.
  #[inline]
  pub const fn maintenance_margin(&self) -> Decimal {
    self.maintenance_margin
  }

  /// Collateral available for new cross-margin exposure, in USDC (negative indicates shortfall).
  #[inline]
  pub const fn available(&self) -> Decimal {
    self.available
  }
}

/// Collateral, balance, and margin usage for a single isolated-margin market.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct IsolatedSummary {
  symbol: Symbol,
  allocated: Decimal,
  balance: Decimal,
  initial_margin: Decimal,
  maintenance_margin: Decimal,
  available: Decimal,
}

impl IsolatedSummary {
  /// Instrument symbol for this isolated margin allocation.
  #[inline]
  pub const fn symbol(&self) -> &Symbol {
    &self.symbol
  }

  /// Collateral allocated to this isolated market, in USDC.
  #[inline]
  pub const fn allocated(&self) -> Decimal {
    self.allocated
  }

  /// Allocated collateral plus the isolated position's unrealized PnL, in USDC.
  #[inline]
  pub const fn balance(&self) -> Decimal {
    self.balance
  }

  /// Initial margin required for this isolated market, in USDC.
  #[inline]
  pub const fn initial_margin(&self) -> Decimal {
    self.initial_margin
  }

  /// Maintenance margin required for this isolated market, in USDC.
  #[inline]
  pub const fn maintenance_margin(&self) -> Decimal {
    self.maintenance_margin
  }

  /// Collateral available for new exposure in this isolated market, in USDC.
  #[inline]
  pub const fn available(&self) -> Decimal {
    self.available
  }
}

/// Account equity and margin summary returned by `GET /v1/account`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Account {
  equity: Decimal,
  unrealized_pnl: Decimal,
  initial_margin: Decimal,
  maintenance_margin: Decimal,
  cross: CrossSummary,
  isolated: std::vec::Vec<IsolatedSummary>,
}

impl Account {
  /// Total account equity (collateral plus unrealized PnL at current mark prices), in USDC.
  #[inline]
  pub const fn equity(&self) -> Decimal {
    self.equity
  }

  /// Total unrealized profit or loss across all open positions, in USDC.
  #[inline]
  pub const fn unrealized_pnl(&self) -> Decimal {
    self.unrealized_pnl
  }

  /// Total initial margin required across all open positions, in USDC.
  #[inline]
  pub const fn initial_margin(&self) -> Decimal {
    self.initial_margin
  }

  /// Total maintenance margin required across all open positions, in USDC.
  #[inline]
  pub const fn maintenance_margin(&self) -> Decimal {
    self.maintenance_margin
  }

  /// Cross-margin balance and margin summary.
  #[inline]
  pub const fn cross(&self) -> &CrossSummary {
    &self.cross
  }

  /// Per-market summaries for every market with allocated isolated collateral.
  #[inline]
  pub fn isolated(&self) -> &[IsolatedSummary] {
    &self.isolated
  }
}

/// Caller's position on a single market returned by `GET /v1/positions` and
/// `GET /v1/positions/{symbol}`.
///
/// `GET /v1/positions/{symbol}` returns a position with zero [`size`](Self::size) when flat,
/// with open-position fields set to `None`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Position {
  symbol: Symbol,
  size: Decimal,
  unrealized_pnl: Decimal,
  realized_pnl: Decimal,
  cum_funding: Decimal,
  initial_margin: Decimal,
  maintenance_margin: Decimal,
  margin_mode: MarginMode,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  entry_price: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_price: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidation_price: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  leverage: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  isolated_margin: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_timestamp_millis"
    )
  )]
  opened_at: Option<Timestamp>,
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
  /// Instrument symbol.
  #[inline]
  pub const fn symbol(&self) -> &Symbol {
    &self.symbol
  }

  /// Signed position size in underlying units (`> 0` long, `< 0` short, `0` flat).
  #[inline]
  pub const fn size(&self) -> Decimal {
    self.size
  }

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

  /// Unrealized profit or loss at the current mark price, in USDC.
  #[inline]
  pub const fn unrealized_pnl(&self) -> Decimal {
    self.unrealized_pnl
  }

  /// Net realized profit or loss over the position's lifetime (including funding), in USDC.
  #[inline]
  pub const fn realized_pnl(&self) -> Decimal {
    self.realized_pnl
  }

  /// Net funding over the position's lifetime, in USDC (positive received, negative paid).
  #[inline]
  pub const fn cum_funding(&self) -> Decimal {
    self.cum_funding
  }

  /// Initial margin required for this position, in USDC.
  #[inline]
  pub const fn initial_margin(&self) -> Decimal {
    self.initial_margin
  }

  /// Maintenance margin required to keep this position open, in USDC.
  #[inline]
  pub const fn maintenance_margin(&self) -> Decimal {
    self.maintenance_margin
  }

  /// Margin mode for this market (`cross` or `isolated`).
  #[inline]
  pub const fn margin_mode(&self) -> MarginMode {
    self.margin_mode
  }

  /// Average entry price in USDC per underlying unit (`None` when flat).
  #[inline]
  pub const fn entry_price(&self) -> Option<Decimal> {
    self.entry_price
  }

  /// Current mark price in USDC per underlying unit (`None` when flat and unquoted).
  #[inline]
  pub const fn mark_price(&self) -> Option<Decimal> {
    self.mark_price
  }

  /// Estimated liquidation mark price in USDC (`None` when flat or overcollateralized).
  #[inline]
  pub const fn liquidation_price(&self) -> Option<Decimal> {
    self.liquidation_price
  }

  /// Configured leverage multiplier for this market (for example, `10` for 10x).
  #[inline]
  pub const fn leverage(&self) -> Option<Decimal> {
    self.leverage
  }

  /// Collateral allocated to this market in USDC (`None` for cross-margin positions).
  #[inline]
  pub const fn isolated_margin(&self) -> Option<Decimal> {
    self.isolated_margin
  }

  /// Timestamp when the position was opened (`None` when flat).
  #[inline]
  pub const fn opened_at(&self) -> Option<Timestamp> {
    self.opened_at
  }

  /// Timestamp when the position was last updated (`None` when flat).
  #[inline]
  pub const fn updated_at(&self) -> Option<Timestamp> {
    self.updated_at
  }
}

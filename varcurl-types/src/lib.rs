#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, allow(unused_attributes))]
#![deny(missing_docs)]

#[cfg(all(not(feature = "std"), not(test), feature = "alloc"))]
extern crate alloc as std;

#[cfg(all(not(feature = "std"), test))]
#[allow(unused_extern_crates)]
extern crate std;

/// The version of this crate, as `Cargo.toml` declares it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[macro_use]
mod macros;

mod decimal;
mod primitives;

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
mod utils;

/// Error types for parsing, validation, and Variational Omni API error envelopes.
pub mod error;

/// Account balance, margin summary, and position models.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod account;

/// Confirmed fill and trade origin models.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod fill;

/// API status, instrument specification, and ticker models.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub mod market;

/// Order placement, lifecycle, cancellation, and query models.
pub mod order;

/// Public read-only `/metadata/v2/stats` market overview, funding, and indicative quote models.
pub mod stats;

pub use decimal::Decimal;
pub use packvec::Utf8Bytes;
pub use primitives::{
  ChildOrderSize, MarginMode, OrderId, PricePrecision, Side, TradeId, TriggerBy,
};
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
pub use primitives::{ClientOrderId, Cursor, Page, RequestId, Symbol};

#[cfg(any(feature = "std", feature = "alloc"))]
#[inline]
pub(crate) fn utf8_from_string(s: std::string::String) -> Utf8Bytes {
  #[cfg(target_has_atomic = "ptr")]
  {
    Utf8Bytes::from(s)
  }
  #[cfg(not(target_has_atomic = "ptr"))]
  {
    Utf8Bytes::copy_from_str(s.as_str())
  }
}

#[cfg(test)]
mod tests;

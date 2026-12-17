//! Transport-blind Variational Omni REST `/v1` and legacy `/metadata/v2/stats` operations.

/// Account equity, margin summary, and position operations (`/v1/account`, `/v1/positions*`).
pub mod account;
/// Request body containers and RFC 3986 query/path formatting helpers.
pub mod body;
/// Pluggable JSON codec seam and Variational Omni response decoders.
pub mod codec;
/// Confirmed fill history operation (`GET /v1/fills`).
pub mod fill;
/// API specification and operational status operations (`GET /v1/openapi.json`, `GET /v1/status`).
pub mod info;
/// Instrument specification and ticker operations (`/v1/instruments*`, `/v1/tickers*`).
pub mod market;
/// Encoded HTTP requests and the [`HttpOperation`] trait.
pub mod operation;
/// Order placement, listing, cancellation, lookup, and history operations (`/v1/orders*`).
pub mod order;
/// Legacy unauthenticated public market stats operation (`GET /metadata/v2/stats`).
pub mod stats;

pub use account::{GetAccount, GetPosition, ListPositions};
pub use body::EncodedBody;
#[cfg(feature = "serde")]
#[cfg_attr(
  docsrs,
  doc(cfg(all(feature = "serde", any(feature = "std", feature = "alloc"))))
)]
pub use codec::{
  DefaultJsonCodec, JsonCodec, SerdeJson, decode_omni_raw_utf8, decode_omni_response,
};
pub use fill::ListFills;
pub use info::{GetOpenApiSpec, GetStatus};
pub use market::{GetInstrument, GetTicker, ListInstruments, ListTickers};
pub use operation::{EncodedRequest, EndpointHost, HttpOperation};
pub use order::{CancelOrder, CancelOrders, GetOrder, ListOrderHistory, ListOrders, PlaceOrder};
pub use stats::GetMarketStats;

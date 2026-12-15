#[cfg(any(feature = "std", feature = "alloc"))]
use core::time::Duration;
#[cfg(any(feature = "std", feature = "alloc"))]
use derive_more::Display;
#[cfg(any(feature = "std", feature = "alloc"))]
use jiff::Timestamp;
#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
use serde::{Deserialize, Serialize};
use vitrina::View;

#[cfg(any(feature = "std", feature = "alloc"))]
use crate::{RequestId, Utf8Bytes, order::Order};

/// Error returned when parsing a [`Decimal`](crate::Decimal) fails.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("{0}")]
pub struct ParseDecimalError(pub(crate) rust_decimal::Error);

/// Error returned when parsing a UUID-backed identifier such as [`OrderId`](crate::OrderId) or
/// [`TradeId`](crate::TradeId) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ParseUuidError(pub(crate) uuid::Error);

/// Error returned when parsing a [`Side`](crate::Side) fails.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("invalid order side (expected `buy` or `sell`)")]
pub struct ParseSideError(pub(crate) ());

/// Error returned when parsing a [`TriggerBy`](crate::TriggerBy) fails.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("invalid trigger price source (expected `mark` or `quote`)")]
pub struct ParseTriggerByError(pub(crate) ());

/// Error returned when parsing a [`MarginMode`](crate::MarginMode) fails.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("invalid margin mode (expected `cross` or `isolated`)")]
pub struct ParseMarginModeError(pub(crate) ());

/// Error returned when parsing a [`ChildOrderSize`](crate::ChildOrderSize) fails.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("invalid child order size mode (expected `parent` or `position`)")]
pub struct ParseChildOrderSizeError(pub(crate) ());

/// Error returned when parsing a [`ContractType`](crate::stats::ContractType) fails.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("invalid contract type (expected `perpetual` or `swap`)")]
pub struct ParseContractTypeError(pub(crate) ());

/// Error returned when parsing a [`TriggerOrderSize`](crate::order::TriggerOrderSize) fails.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("invalid trigger order size (expected `position` or a decimal): {0}")]
pub struct ParseTriggerOrderSizeError(#[from] pub(crate) ParseDecimalError);

/// Error returned when validating a `ClientOrderId` fails.
///
/// Variational Omni requires client order identifiers to be 1 to 36 ASCII bytes drawn from
/// `[A-Za-z0-9_:-]`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(
  view = copy,
  is(attrs(inline)),
  unwrap(attrs(inline)),
  try_unwrap(attrs(inline)),
)]
pub enum ParseClientOrderIdError {
  /// The identifier was empty.
  #[error("client order id must not be empty")]
  Empty,
  /// The identifier exceeded the 36-byte maximum length.
  #[error("client order id length {0} exceeds maximum of 36 bytes")]
  TooLong(usize),
  /// The identifier contained a byte outside `[A-Za-z0-9_:-]`.
  #[error("client order id contains invalid byte 0x{0:02x}")]
  InvalidByte(u8),
}

/// Machine-readable error code returned in [`ErrorBody`].
///
/// Covers all 51 codes defined in Variational Omni's OpenAPI 3.1.0 specification plus
/// `ip_not_allowed` returned by the production beta edge gateway. Unknown future codes decode into
/// [`ErrorCode::Other`] unless `strict-serde` is enabled.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum ErrorCode {
  /// Unknown route (`"not_found"`, HTTP 404).
  NotFound,
  /// Unsupported HTTP method (`"method_not_allowed"`, HTTP 405).
  MethodNotAllowed,
  /// Request timed out before changing state (`"request_timeout"`, HTTP 504).
  RequestTimeout,
  /// Write timed out and may have succeeded (`"outcome_unknown"`, HTTP 504).
  OutcomeUnknown,
  /// Invalid query parameter combination or value (`"invalid_query"`, HTTP 400).
  InvalidQuery,
  /// Invalid path parameter (`"invalid_path"`, HTTP 400).
  InvalidPath,
  /// Invalid Content-Type, JSON syntax, or body shape (`"invalid_body"`, HTTP 400).
  InvalidBody,
  /// One or more request fields failed validation (`"validation_failed"`, HTTP 422).
  ValidationFailed,
  /// Pagination cursor was not issued by this API (`"invalid_cursor"`, HTTP 400).
  InvalidCursor,
  /// Request body exceeded 64 KiB (`"body_too_large"`, HTTP 413).
  BodyTooLarge,
  /// No instrument matched the requested symbol (`"unknown_symbol"`, HTTP 422).
  UnknownSymbol,
  /// Required authentication headers were missing (`"missing_credentials"`, HTTP 401).
  MissingCredentials,
  /// An authentication header was malformed or duplicated (`"malformed_credentials"`, HTTP 401).
  MalformedCredentials,
  /// Request timestamp fell outside the accepted clock skew window (`"timestamp_out_of_window"`, HTTP 401).
  TimestampOutOfWindow,
  /// No API key exists for the given public key in this environment (`"unknown_key"`, HTTP 401).
  UnknownKey,
  /// Ed25519 signature verification failed (`"invalid_signature"`, HTTP 401).
  InvalidSignature,
  /// API key has been revoked (`"key_revoked"`, HTTP 401).
  KeyRevoked,
  /// API key has expired (`"key_expired"`, HTTP 401).
  KeyExpired,
  /// API key lacks the required `trade` scope (`"insufficient_scope"`, HTTP 403).
  InsufficientScope,
  /// Duplicate signed write request rejected by replay guard (`"replayed_request"`, HTTP 409).
  ReplayedRequest,
  /// Caller IP is not on the production beta allowlist (`"ip_not_allowed"`, HTTP 403).
  IpNotAllowed,
  /// Sliding weight rate limit exceeded (`"rate_limited"`, HTTP 429).
  RateLimited,
  /// Server overloaded (`"overloaded"`, HTTP 503).
  Overloaded,
  /// No trading account exists for the API key owner (`"account_not_found"`, HTTP 404).
  AccountNotFound,
  /// Account first deposit has not confirmed yet (`"account_pending"`, HTTP 409).
  AccountPending,
  /// Price exceeds the instrument's `price_precision` (`"invalid_price_increment"`, HTTP 422).
  InvalidPriceIncrement,
  /// Market is closed or halted (`"market_not_trading"`, HTTP 422).
  MarketNotTrading,
  /// Market status service unavailable (`"market_status_unavailable"`, HTTP 503).
  MarketStatusUnavailable,
  /// Account is not permitted to trade this instrument (`"instrument_not_permitted"`, HTTP 403).
  InstrumentNotPermitted,
  /// Instrument is listed but cannot be traded right now (`"instrument_not_supported"`, HTTP 422).
  InstrumentNotSupported,
  /// Instrument is close-only (`"reduce_only_required"`, HTTP 422).
  ReduceOnlyRequired,
  /// No open position to reduce (`"no_position_to_reduce"`, HTTP 422).
  NoPositionToReduce,
  /// Reduce-only order side would increase the position (`"reduce_only_wrong_side"`, HTTP 422).
  ReduceOnlyWrongSide,
  /// Reduce-only order size exceeds open position (`"reduce_only_exceeds_position"`, HTTP 422).
  ReduceOnlyExceedsPosition,
  /// Attached TP/SL trigger price is on the wrong side of entry (`"invalid_trigger_price"`, HTTP 422).
  InvalidTriggerPrice,
  /// Order conflicts with an existing TP/SL on the instrument (`"conflicting_order"`, HTTP 409).
  ConflictingOrder,
  /// Too many open orders of this kind on the instrument (`"too_many_orders"`, HTTP 422).
  TooManyOrders,
  /// Account reached its total resting order limit (`"too_many_resting_orders"`, HTTP 422).
  TooManyRestingOrders,
  /// Order notional is below the instrument minimum (`"below_min_notional"`, HTTP 422).
  BelowMinNotional,
  /// Order notional exceeds the maximum (`"above_max_notional"`, HTTP 422).
  AboveMaxNotional,
  /// Order size is not a valid multiple of `size_step` (`"invalid_size_increment"`, HTTP 422).
  InvalidSizeIncrement,
  /// Order would breach a market risk limit (`"market_limit_exceeded"`, HTTP 422).
  MarketLimitExceeded,
  /// Risk check service unavailable (`"risk_check_unavailable"`, HTTP 503).
  RiskCheckUnavailable,
  /// Order size exceeds available OLP liquidity (`"size_exceeds_liquidity"`, HTTP 422).
  SizeExceedsLiquidity,
  /// Quote service unavailable (`"quote_unavailable"`, HTTP 503).
  QuoteUnavailable,
  /// Account already used this `client_order_id` (`"duplicate_client_order_id"`, HTTP 409).
  DuplicateClientOrderId,
  /// No order matched the given identifier (`"order_not_found"`, HTTP 404).
  OrderNotFound,
  /// Order cannot be canceled because it already filled (`"order_filled"`, HTTP 409).
  OrderFilled,
  /// Order cannot be canceled because it was rejected (`"order_rejected"`, HTTP 409).
  OrderRejected,
  /// Order cannot be canceled because it is queued for execution (`"order_queued"`, HTTP 409).
  OrderQueued,
  /// Required upstream service unavailable (`"service_unavailable"`, HTTP 503).
  ServiceUnavailable,
  /// Unexpected server error (`"internal_error"`, HTTP 500).
  InternalError,
  /// An error code string not yet explicitly modeled by this crate.
  Other(Utf8Bytes),
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl ErrorCode {
  /// Returns the wire-format error code string.
  #[inline]
  pub fn as_str(&self) -> &str {
    match self {
      Self::NotFound => "not_found",
      Self::MethodNotAllowed => "method_not_allowed",
      Self::RequestTimeout => "request_timeout",
      Self::OutcomeUnknown => "outcome_unknown",
      Self::InvalidQuery => "invalid_query",
      Self::InvalidPath => "invalid_path",
      Self::InvalidBody => "invalid_body",
      Self::ValidationFailed => "validation_failed",
      Self::InvalidCursor => "invalid_cursor",
      Self::BodyTooLarge => "body_too_large",
      Self::UnknownSymbol => "unknown_symbol",
      Self::MissingCredentials => "missing_credentials",
      Self::MalformedCredentials => "malformed_credentials",
      Self::TimestampOutOfWindow => "timestamp_out_of_window",
      Self::UnknownKey => "unknown_key",
      Self::InvalidSignature => "invalid_signature",
      Self::KeyRevoked => "key_revoked",
      Self::KeyExpired => "key_expired",
      Self::InsufficientScope => "insufficient_scope",
      Self::ReplayedRequest => "replayed_request",
      Self::IpNotAllowed => "ip_not_allowed",
      Self::RateLimited => "rate_limited",
      Self::Overloaded => "overloaded",
      Self::AccountNotFound => "account_not_found",
      Self::AccountPending => "account_pending",
      Self::InvalidPriceIncrement => "invalid_price_increment",
      Self::MarketNotTrading => "market_not_trading",
      Self::MarketStatusUnavailable => "market_status_unavailable",
      Self::InstrumentNotPermitted => "instrument_not_permitted",
      Self::InstrumentNotSupported => "instrument_not_supported",
      Self::ReduceOnlyRequired => "reduce_only_required",
      Self::NoPositionToReduce => "no_position_to_reduce",
      Self::ReduceOnlyWrongSide => "reduce_only_wrong_side",
      Self::ReduceOnlyExceedsPosition => "reduce_only_exceeds_position",
      Self::InvalidTriggerPrice => "invalid_trigger_price",
      Self::ConflictingOrder => "conflicting_order",
      Self::TooManyOrders => "too_many_orders",
      Self::TooManyRestingOrders => "too_many_resting_orders",
      Self::BelowMinNotional => "below_min_notional",
      Self::AboveMaxNotional => "above_max_notional",
      Self::InvalidSizeIncrement => "invalid_size_increment",
      Self::MarketLimitExceeded => "market_limit_exceeded",
      Self::RiskCheckUnavailable => "risk_check_unavailable",
      Self::SizeExceedsLiquidity => "size_exceeds_liquidity",
      Self::QuoteUnavailable => "quote_unavailable",
      Self::DuplicateClientOrderId => "duplicate_client_order_id",
      Self::OrderNotFound => "order_not_found",
      Self::OrderFilled => "order_filled",
      Self::OrderRejected => "order_rejected",
      Self::OrderQueued => "order_queued",
      Self::ServiceUnavailable => "service_unavailable",
      Self::InternalError => "internal_error",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_known_str(s: &str) -> Option<Self> {
    match s {
      "not_found" => Some(Self::NotFound),
      "method_not_allowed" => Some(Self::MethodNotAllowed),
      "request_timeout" => Some(Self::RequestTimeout),
      "outcome_unknown" => Some(Self::OutcomeUnknown),
      "invalid_query" => Some(Self::InvalidQuery),
      "invalid_path" => Some(Self::InvalidPath),
      "invalid_body" => Some(Self::InvalidBody),
      "validation_failed" => Some(Self::ValidationFailed),
      "invalid_cursor" => Some(Self::InvalidCursor),
      "body_too_large" => Some(Self::BodyTooLarge),
      "unknown_symbol" => Some(Self::UnknownSymbol),
      "missing_credentials" => Some(Self::MissingCredentials),
      "malformed_credentials" => Some(Self::MalformedCredentials),
      "timestamp_out_of_window" => Some(Self::TimestampOutOfWindow),
      "unknown_key" => Some(Self::UnknownKey),
      "invalid_signature" => Some(Self::InvalidSignature),
      "key_revoked" => Some(Self::KeyRevoked),
      "key_expired" => Some(Self::KeyExpired),
      "insufficient_scope" => Some(Self::InsufficientScope),
      "replayed_request" => Some(Self::ReplayedRequest),
      "ip_not_allowed" => Some(Self::IpNotAllowed),
      "rate_limited" => Some(Self::RateLimited),
      "overloaded" => Some(Self::Overloaded),
      "account_not_found" => Some(Self::AccountNotFound),
      "account_pending" => Some(Self::AccountPending),
      "invalid_price_increment" => Some(Self::InvalidPriceIncrement),
      "market_not_trading" => Some(Self::MarketNotTrading),
      "market_status_unavailable" => Some(Self::MarketStatusUnavailable),
      "instrument_not_permitted" => Some(Self::InstrumentNotPermitted),
      "instrument_not_supported" => Some(Self::InstrumentNotSupported),
      "reduce_only_required" => Some(Self::ReduceOnlyRequired),
      "no_position_to_reduce" => Some(Self::NoPositionToReduce),
      "reduce_only_wrong_side" => Some(Self::ReduceOnlyWrongSide),
      "reduce_only_exceeds_position" => Some(Self::ReduceOnlyExceedsPosition),
      "invalid_trigger_price" => Some(Self::InvalidTriggerPrice),
      "conflicting_order" => Some(Self::ConflictingOrder),
      "too_many_orders" => Some(Self::TooManyOrders),
      "too_many_resting_orders" => Some(Self::TooManyRestingOrders),
      "below_min_notional" => Some(Self::BelowMinNotional),
      "above_max_notional" => Some(Self::AboveMaxNotional),
      "invalid_size_increment" => Some(Self::InvalidSizeIncrement),
      "market_limit_exceeded" => Some(Self::MarketLimitExceeded),
      "risk_check_unavailable" => Some(Self::RiskCheckUnavailable),
      "size_exceeds_liquidity" => Some(Self::SizeExceedsLiquidity),
      "quote_unavailable" => Some(Self::QuoteUnavailable),
      "duplicate_client_order_id" => Some(Self::DuplicateClientOrderId),
      "order_not_found" => Some(Self::OrderNotFound),
      "order_filled" => Some(Self::OrderFilled),
      "order_rejected" => Some(Self::OrderRejected),
      "order_queued" => Some(Self::OrderQueued),
      "service_unavailable" => Some(Self::ServiceUnavailable),
      "internal_error" => Some(Self::InternalError),
      _ => None,
    }
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
open_str_enum_impls!(ErrorCode, "an API error code");

/// Field-level validation error reported in [`ErrorBody::error_fields`].
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct InvalidField {
  /// Dotted path of the invalid request field.
  field: Utf8Bytes,
  /// Machine-readable validation error code for [`field`](Self::field).
  code: Utf8Bytes,
}

/// Standard JSON error envelope returned by Variational Omni `/v1` endpoints.
#[cfg(any(feature = "std", feature = "alloc"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "std", feature = "alloc"))))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(get(const, attrs(inline)))]
#[error("{error_code}: {error_message}")]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ErrorBody {
  /// Stable machine-readable error code for programmatic handling.
  error_code: ErrorCode,
  /// Human-readable error explanation (subject to change across server releases).
  #[view(get(const = false))]
  error_message: Utf8Bytes,
  /// Request correlation identifier matching `x-request-id`, if present.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  request_id: Option<RequestId>,
  /// Suggested retry delay in milliseconds, if present.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  retry_after_ms: Option<u64>,
  /// Server clock used to validate `x-request-timestamp-ms` on `timestamp_out_of_window`.
  #[view(get(rename = server_time, by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_timestamp_millis"
    )
  )]
  server_time_ms: Option<Timestamp>,
  /// Field-level validation errors for `validation_failed`, `invalid_price_increment`, and
  /// `invalid_trigger_price`.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  error_fields: Option<std::vec::Vec<InvalidField>>,
  /// Order associated with `duplicate_client_order_id`, `order_filled`, `order_rejected`, or
  /// `order_queued`, when retrievable.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  order: Option<std::boxed::Box<Order>>,
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl ErrorBody {
  /// Suggested retry delay as a [`Duration`], if present.
  #[inline]
  pub const fn retry_after(&self) -> Option<Duration> {
    match self.retry_after_ms {
      Some(ms) => Some(Duration::from_millis(ms)),
      None => None,
    }
  }

  /// Server clock in Unix epoch milliseconds on `timestamp_out_of_window`.
  #[inline]
  pub fn server_time_ms(&self) -> Option<i64> {
    self.server_time_ms.map(Timestamp::as_millisecond)
  }
}

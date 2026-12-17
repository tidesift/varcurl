//! Order placement, cancellation, listing, history, and lookup operations (`/v1/orders*`).

#[cfg(feature = "serde")]
use std::string::{String, ToString as _};

use varcurl_types::{
  OrderId, Page,
  order::{
    CancelOrderTarget, CancelOrdersTarget, CanceledOrders, HistoryQuery, ListOrdersQuery, Order,
    PlaceOrderBody, PlacedOrders,
  },
};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{BodyTooLargeError, DecodeError, EncodeError, InvalidLimitError, InvalidTimeRangeError},
  http::{
    body::{EncodedBody, QueryBuilder},
    codec::{JsonCodec, decode_omni_response},
    market::validate_non_empty_symbol,
    operation::EncodedRequest,
  },
  network::{HttpMethod, MAX_ORDER_BODY_BYTES},
};
use crate::{
  http::operation::{EndpointHost, HttpOperation},
  network::AuthScope,
};

#[cfg(feature = "serde")]
pub(crate) fn encode_history_query(
  path: &str,
  query: &HistoryQuery,
) -> Result<String, EncodeError> {
  let mut qb = QueryBuilder::new();
  if let Some(symbol) = query.symbol() {
    let s = validate_non_empty_symbol(symbol)?;
    qb.push_str("symbol", s);
  }
  let start_ms = query.start().map(jiff::Timestamp::as_millisecond);
  let end_ms = query.end().map(jiff::Timestamp::as_millisecond);
  if let (Some(start), Some(end)) = (start_ms, end_ms)
    && start > end
  {
    return Err(EncodeError::InvalidTimeRange(InvalidTimeRangeError::new(
      start, end,
    )));
  }
  if let Some(start) = start_ms {
    qb.push_i64("start", start);
  }
  if let Some(end) = end_ms {
    qb.push_i64("end", end);
  }
  if let Some(limit) = query.limit() {
    if !(HistoryQuery::MIN_LIMIT..=HistoryQuery::MAX_LIMIT).contains(&limit) {
      return Err(EncodeError::InvalidLimit(InvalidLimitError::new(
        limit,
        HistoryQuery::MIN_LIMIT,
        HistoryQuery::MAX_LIMIT,
      )));
    }
    qb.push_u16("limit", limit);
  }
  if let Some(cursor) = query.cursor() {
    if cursor.as_str().is_empty() {
      return Err(EncodeError::InvalidParameter(
        varcurl_types::Utf8Bytes::from_static("cursor must not be empty"),
      ));
    }
    qb.push_str("cursor", cursor.as_str());
  }
  Ok(qb.finish(path))
}

/// `POST /v1/orders` — submits a market, limit, standalone take-profit, or standalone stop-loss
/// order (optionally with attached TP/SL child orders).
///
/// Requires `trade` scope, enforces Variational's 64 KiB body cap (`MAX_ORDER_BODY_BYTES`), is
/// protected by single-use signature replay detection (`409 replayed_request`), and returns HTTP
/// `202 Accepted` with [`PlacedOrders`]. On HTTP `504` `outcome_unknown`, verify state via
/// [`ListOrders`] and reuse the original `client_order_id` before retrying.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct PlaceOrder {
  /// Tagged order placement payload (`market`, `limit`, `take_profit`, or `stop_loss`).
  #[view(new(into))]
  body: PlaceOrderBody,
}

impl HttpOperation for PlaceOrder {
  type Response = PlacedOrders;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Trade;
  const REPLAY_GUARDED: bool = true;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, codec: &C) -> Result<EncodedRequest, EncodeError> {
    let bytes = codec.encode_vec(&self.body)?;
    if bytes.len() > MAX_ORDER_BODY_BYTES {
      return Err(EncodeError::BodyTooLarge(BodyTooLargeError::new(
        bytes.len(),
        MAX_ORDER_BODY_BYTES,
      )));
    }
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Post,
      "/v1/orders",
      EncodedBody::Json(bytes),
      Self::SCOPE,
      Self::REPLAY_GUARDED,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_omni_response(codec, status, body)
  }
}

/// `GET /v1/orders` — lists active orders (`All` or filtered by `Symbol`), or looks up a single
/// order in any lifecycle status by `ClientOrderId`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct ListOrders {
  /// Mutually-exclusive filter (`All`, `Symbol`, or `ClientOrderId`).
  #[view(new(into))]
  query: ListOrdersQuery,
}

impl ListOrders {
  /// Creates a [`ListOrders`] request listing all active orders across all instruments.
  #[inline]
  pub const fn all() -> Self {
    Self {
      query: ListOrdersQuery::All,
    }
  }
}

impl HttpOperation for ListOrders {
  type Response = Page<Order>;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Read;
  const REPLAY_GUARDED: bool = false;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new();
    match &self.query {
      ListOrdersQuery::All => {}
      ListOrdersQuery::Symbol(symbol) => {
        let s = validate_non_empty_symbol(symbol)?;
        qb.push_str("symbol", s);
      }
      ListOrdersQuery::ClientOrderId(client_id) => {
        qb.push_str("client_order_id", client_id.as_str());
      }
    }
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Get,
      qb.finish("/v1/orders"),
      EncodedBody::Empty,
      Self::SCOPE,
      Self::REPLAY_GUARDED,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_omni_response(codec, status, body)
  }
}

/// `DELETE /v1/orders` — cancels one order by server UUID (`order_id`) or `client_order_id`.
///
/// Requires `trade` scope and single-use signature replay protection. Idempotent on
/// already-canceled orders.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct CancelOrder {
  /// Target selector (`order_id` XOR `client_order_id`).
  #[view(new(into))]
  target: CancelOrderTarget,
}

impl HttpOperation for CancelOrder {
  type Response = Order;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Trade;
  const REPLAY_GUARDED: bool = true;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new();
    match &self.target {
      CancelOrderTarget::OrderId(order_id) => {
        let id_str = order_id.to_string();
        qb.push_str("order_id", &id_str);
      }
      CancelOrderTarget::ClientOrderId(client_id) => {
        qb.push_str("client_order_id", client_id.as_str());
      }
    }
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Delete,
      qb.finish("/v1/orders"),
      EncodedBody::Empty,
      Self::SCOPE,
      Self::REPLAY_GUARDED,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_omni_response(codec, status, body)
  }
}

/// `DELETE /v1/orders/batch` — cancels all cancelable orders globally (`all=true`) or on a single
/// instrument (`symbol=...`).
///
/// Requires `trade` scope and single-use signature replay protection.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct CancelOrders {
  /// Batch cancellation target (`All` XOR `Symbol`).
  #[view(new(into))]
  target: CancelOrdersTarget,
}

impl CancelOrders {
  /// Creates a batch cancellation request for all cancelable orders across every instrument.
  #[inline]
  pub const fn all() -> Self {
    Self {
      target: CancelOrdersTarget::All,
    }
  }
}

impl HttpOperation for CancelOrders {
  type Response = CanceledOrders;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Trade;
  const REPLAY_GUARDED: bool = true;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let mut qb = QueryBuilder::new();
    match &self.target {
      CancelOrdersTarget::All => {
        qb.push_bool("all", true);
      }
      CancelOrdersTarget::Symbol(symbol) => {
        let s = validate_non_empty_symbol(symbol)?;
        qb.push_str("symbol", s);
      }
    }
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Delete,
      qb.finish("/v1/orders/batch"),
      EncodedBody::Empty,
      Self::SCOPE,
      Self::REPLAY_GUARDED,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_omni_response(codec, status, body)
  }
}

/// `GET /v1/orders/history` — paginated historical order list ordered newest-first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(attrs(inline)))]
pub struct ListOrderHistory {
  /// Optional filter, time window (`start`/`end` ms), page size (`1..=500`), and pagination cursor.
  query: HistoryQuery,
}

impl HttpOperation for ListOrderHistory {
  type Response = Page<Order>;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Read;
  const REPLAY_GUARDED: bool = false;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let path_and_query = encode_history_query("/v1/orders/history", &self.query)?;
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Get,
      path_and_query,
      EncodedBody::Empty,
      Self::SCOPE,
      Self::REPLAY_GUARDED,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_omni_response(codec, status, body)
  }
}

/// `GET /v1/orders/{order_id}` — fetches a single order by server-assigned UUID.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct GetOrder {
  /// Server-assigned order UUID.
  order_id: OrderId,
}

impl HttpOperation for GetOrder {
  type Response = Order;
  const HOST: EndpointHost = EndpointHost::OmniApi;
  const SCOPE: AuthScope = AuthScope::Read;
  const REPLAY_GUARDED: bool = false;
  const WEIGHT: u32 = 1;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, _codec: &C) -> Result<EncodedRequest, EncodeError> {
    let mut path = String::from("/v1/orders/");
    path.push_str(&self.order_id.to_string());
    Ok(EncodedRequest::new(
      Self::HOST,
      HttpMethod::Get,
      path,
      EncodedBody::Empty,
      Self::SCOPE,
      Self::REPLAY_GUARDED,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_omni_response(codec, status, body)
  }
}

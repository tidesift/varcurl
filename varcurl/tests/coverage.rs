#![cfg(all(feature = "std", feature = "transport", feature = "serde"))]

use core::{
  fmt,
  future::Future,
  pin::Pin,
  str::FromStr as _,
  sync::atomic::{AtomicUsize, Ordering},
  task::{Context, Poll, Waker},
  time::Duration,
};
use std::{
  collections::VecDeque,
  sync::{Arc, Mutex},
};

use jiff::Timestamp;
#[cfg(any(feature = "ureq", feature = "reqwest"))]
use varcurl::proto::EndpointOptions;
#[cfg(any(feature = "ureq", feature = "reqwest"))]
use varcurl::transport::HttpClientOptions;
use varcurl::{
  http::{
    AsyncHttpClient, HttpClientError, SyncHttpClient, build_raw_request, parse_rate_limit_headers,
  },
  proto::{
    AuthScope, DefaultJsonCodec, EncodedBody, EncodedRequest, EndpointHost, Endpoints, Environment,
    HttpMethod, JsonCodec, JsonError, MAX_ORDER_BODY_BYTES, PublicKeyHex, RateLimitBudget,
    RequestSigner, SignRequestContext, SignatureHex, SignedHeaders, SigningError,
    X_REQUEST_TIMESTAMP_MS_HEADER, X_VARIATIONAL_KEY_HEADER, X_VARIATIONAL_SIGNATURE_HEADER,
    http::{
      CancelOrder, CancelOrders, GetAccount, GetInstrument, GetMarketStats, GetOpenApiSpec,
      GetOrder, GetPosition, GetStatus, GetTicker, ListFills, ListInstruments, ListOrderHistory,
      ListOrders, ListPositions, ListTickers, PlaceOrder,
    },
  },
  transport::{
    AsyncHttpTransport, BoxHttpFuture, RawHttpRequest, RawHttpResponse, SyncHttpTransport,
    http_types::{HeaderMap, HeaderName, HeaderValue, StatusCode, Version, header::CONTENT_TYPE},
  },
  types::{
    ClientOrderId, Cursor, Decimal, MarginMode, OrderId, Side, Symbol, TriggerBy, Utf8Bytes,
    error::ErrorCode,
    fill::TradeType,
    order::{
      CancelOrderTarget, CancelOrdersTarget, ChildOrderBody, HistoryQuery, ListOrdersQuery,
      OrderStatus, PlaceLimitOrder, PlaceMarketOrder, PlaceOrderBody,
    },
  },
};

const TEST_PUBKEY: &str = "0x17cb79fb2b4120f2b1ec65e4198d6e08b28e813feb01e4a400839b85e18080ce";
const TEST_SIG: &str = "0x220cd5edab6547e74fb79110fe4c2fcd9a6cbd014ce96874d5c527d3d2a51010d3712df3af73ec76d7223b8a8c16567613b6f658d3db2dfeed75d79d2d5f790f";

const INSTRUMENT_JSON: &str = r#"{
  "symbol": "BTC-PERP",
  "underlying": "BTC",
  "settlement_asset": "USDC",
  "contract_multiplier": 1,
  "price_precision": {
    "min_decimal_figures": 2,
    "max_decimal_only_figures": 4,
    "max_significant_figures": 6
  },
  "min_notional": "10",
  "close_only": false,
  "margin_modes": ["cross", "isolated"],
  "status": "open",
  "size_step": "0.001",
  "next_open_at": null,
  "next_close_at": null,
  "scheduled_delist_at": null
}"#;

const TICKER_JSON: &str = r#"{
  "symbol": "BTC-PERP",
  "mark_price": "95000.25",
  "index_price": "95001.00",
  "updated_at": 1796621764986
}"#;

const ACCOUNT_JSON: &str = r#"{
  "equity": "12500.50",
  "unrealized_pnl": "-150.25",
  "initial_margin": "2000.00",
  "maintenance_margin": "1000.00",
  "cross": {
    "balance": "10000.50",
    "initial_margin": "1500.00",
    "maintenance_margin": "750.00",
    "available": "8500.50"
  },
  "isolated": []
}"#;

const POSITION_JSON: &str = r#"{
  "symbol": "BTC-PERP",
  "size": "0.5",
  "entry_price": "94000.0",
  "mark_price": "95000.0",
  "unrealized_pnl": "500.0",
  "realized_pnl": "12.5",
  "cum_funding": "-3.25",
  "initial_margin": "950.0",
  "maintenance_margin": "475.0",
  "liquidation_price": "80000.0",
  "margin_mode": "cross",
  "leverage": "50",
  "isolated_margin": null,
  "opened_at": 1796600000000,
  "updated_at": 1796620000000
}"#;

const ORDER_JSON: &str = r#"{
  "order_id": "550e8400-e29b-41d4-a716-446655440000",
  "client_order_id": "bot:ord-1",
  "parent_order_id": null,
  "symbol": "BTC-PERP",
  "side": "buy",
  "size": "0.25",
  "reduce_only": false,
  "max_slippage": "0.01",
  "created_at": 1796621764000,
  "type": "market",
  "status": "filled",
  "fill_price": "95012.34"
}"#;

const FILLS_PAGE_JSON: &str = r#"{
  "results": [
    {
      "trade_id": "660e8400-e29b-41d4-a716-446655440000",
      "order_id": "550e8400-e29b-41d4-a716-446655440000",
      "client_order_id": "bot:ord-1",
      "symbol": "BTC-PERP",
      "type": "trade",
      "side": "buy",
      "size": "0.25",
      "price": "95012.34",
      "created_at": 1796621767500
    }
  ],
  "next": "cursor_older",
  "prev": "cursor_newer"
}"#;

const STATS_JSON: &str = r#"{
  "total_volume_24h": "1287466594.948215",
  "cumulative_volume": "528169870600.738935",
  "tvl": "183673902.884564438319",
  "open_interest": "1132618622.9472275613660689445",
  "num_markets": 600,
  "loss_refund": {
    "pool_size": "0",
    "refunded_24h": "0"
  },
  "listings": []
}"#;

fn block_on<F: Future>(fut: F) -> F::Output {
  let mut cx = Context::from_waker(Waker::noop());
  let mut fut = Box::pin(fut);
  loop {
    match Pin::as_mut(&mut fut).poll(&mut cx) {
      Poll::Ready(out) => return out,
      Poll::Pending => std::thread::yield_now(),
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MockErr(&'static str);

impl fmt::Display for MockErr {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.0)
  }
}

impl std::error::Error for MockErr {}

#[derive(Debug)]
struct MockHttp {
  requests: Mutex<Vec<RawHttpRequest>>,
  responses: Mutex<VecDeque<Result<RawHttpResponse, MockErr>>>,
}

impl MockHttp {
  fn new(responses: Vec<Result<RawHttpResponse, MockErr>>) -> Self {
    Self {
      requests: Mutex::new(Vec::new()),
      responses: Mutex::new(responses.into()),
    }
  }

  fn take_requests(&self) -> Vec<RawHttpRequest> {
    core::mem::take(&mut *self.requests.lock().unwrap())
  }
}

impl SyncHttpTransport for MockHttp {
  type Error = MockErr;

  fn send(&self, request: RawHttpRequest) -> Result<RawHttpResponse, Self::Error> {
    self.requests.lock().unwrap().push(request);
    self
      .responses
      .lock()
      .unwrap()
      .pop_front()
      .unwrap_or(Err(MockErr("no mock response")))
  }
}

impl AsyncHttpTransport for MockHttp {
  type Error = MockErr;

  fn send<'a>(
    &'a self,
    request: RawHttpRequest,
  ) -> BoxHttpFuture<'a, Result<RawHttpResponse, Self::Error>> {
    let res = SyncHttpTransport::send(self, request);
    Box::pin(async move { res })
  }
}

#[derive(Debug, Clone)]
struct RecordedSign {
  environment: Environment,
  method: HttpMethod,
  path_and_query: String,
  body: Vec<u8>,
  timestamp_ms: i64,
  scope: AuthScope,
  replay_guarded: bool,
}

struct RecordingSigner {
  key: PublicKeyHex,
  sig: SignatureHex,
  recorded: Arc<Mutex<Vec<RecordedSign>>>,
  fail: bool,
}

impl RecordingSigner {
  fn new() -> (Self, Arc<Mutex<Vec<RecordedSign>>>) {
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let signer = Self {
      key: PublicKeyHex::parse(TEST_PUBKEY).unwrap(),
      sig: SignatureHex::parse(TEST_SIG).unwrap(),
      recorded: Arc::clone(&recorded),
      fail: false,
    };
    (signer, recorded)
  }

  fn failing() -> Self {
    Self {
      key: PublicKeyHex::parse(TEST_PUBKEY).unwrap(),
      sig: SignatureHex::parse(TEST_SIG).unwrap(),
      recorded: Arc::new(Mutex::new(Vec::new())),
      fail: true,
    }
  }
}

impl RequestSigner for RecordingSigner {
  fn public_key(&self) -> &PublicKeyHex {
    &self.key
  }

  fn sign_request(&self, ctx: &SignRequestContext<'_>) -> Result<SignedHeaders, SigningError> {
    if self.fail {
      return Err(SigningError::Backend(Utf8Bytes::from_static(
        "signer backend failure",
      )));
    }
    self.recorded.lock().unwrap().push(RecordedSign {
      environment: ctx.environment(),
      method: ctx.method(),
      path_and_query: ctx.path_and_query().to_owned(),
      body: ctx.body().to_vec(),
      timestamp_ms: ctx.timestamp_ms(),
      scope: ctx.scope(),
      replay_guarded: ctx.replay_guarded(),
    });
    SignedHeaders::new(self.key.clone(), ctx.timestamp_ms(), self.sig.clone())
  }
}

struct CountingCodec {
  encodes: AtomicUsize,
  decodes: AtomicUsize,
}

impl CountingCodec {
  fn new() -> Self {
    Self {
      encodes: AtomicUsize::new(0),
      decodes: AtomicUsize::new(0),
    }
  }
}

impl JsonCodec for CountingCodec {
  fn encode_vec<T: serde::Serialize + ?Sized>(&self, value: &T) -> Result<Vec<u8>, JsonError> {
    self.encodes.fetch_add(1, Ordering::Relaxed);
    DefaultJsonCodec::default().encode_vec(value)
  }

  fn decode_slice<T: serde::de::DeserializeOwned>(&self, bytes: &[u8]) -> Result<T, JsonError> {
    self.decodes.fetch_add(1, Ordering::Relaxed);
    DefaultJsonCodec::default().decode_slice(bytes)
  }
}

struct OversizeCodec;

impl JsonCodec for OversizeCodec {
  fn encode_vec<T: serde::Serialize + ?Sized>(&self, _value: &T) -> Result<Vec<u8>, JsonError> {
    Ok(vec![b' '; MAX_ORDER_BODY_BYTES + 1])
  }

  fn decode_slice<T: serde::de::DeserializeOwned>(&self, bytes: &[u8]) -> Result<T, JsonError> {
    DefaultJsonCodec::default().decode_slice(bytes)
  }
}

fn raw_response(status: u16, body: &[u8]) -> RawHttpResponse {
  RawHttpResponse::new(
    StatusCode::from_u16(status).unwrap(),
    Version::HTTP_11,
    HeaderMap::new(),
    body.to_vec(),
  )
}

fn all_17_responses() -> Vec<Result<RawHttpResponse, MockErr>> {
  let instruments_page = format!(r#"{{"results":[{INSTRUMENT_JSON}]}}"#);
  let tickers_page = format!(r#"{{"results":[{TICKER_JSON}]}}"#);
  let positions_page = format!(r#"{{"results":[{POSITION_JSON}]}}"#);
  let placed = format!(r#"{{"placed":[{ORDER_JSON}]}}"#);
  let orders_page = format!(r#"{{"results":[{ORDER_JSON}],"next":"cur_next"}}"#);
  let canceled = format!(r#"{{"canceled":[{ORDER_JSON}]}}"#);

  vec![
    Ok(raw_response(200, br#"{"openapi":"3.1.0"}"#)),
    Ok(raw_response(200, br#"{"status":"ok"}"#)),
    Ok(raw_response(200, instruments_page.as_bytes())),
    Ok(raw_response(200, INSTRUMENT_JSON.as_bytes())),
    Ok(raw_response(200, tickers_page.as_bytes())),
    Ok(raw_response(200, TICKER_JSON.as_bytes())),
    Ok(raw_response(200, ACCOUNT_JSON.as_bytes())),
    Ok(raw_response(200, positions_page.as_bytes())),
    Ok(raw_response(200, POSITION_JSON.as_bytes())),
    Ok(raw_response(202, placed.as_bytes())),
    Ok(raw_response(200, orders_page.as_bytes())),
    Ok(raw_response(200, orders_page.as_bytes())),
    Ok(raw_response(200, orders_page.as_bytes())),
    Ok(raw_response(200, ORDER_JSON.as_bytes())),
    Ok(raw_response(200, ORDER_JSON.as_bytes())),
    Ok(raw_response(200, canceled.as_bytes())),
    Ok(raw_response(200, canceled.as_bytes())),
    Ok(raw_response(200, orders_page.as_bytes())),
    Ok(raw_response(200, ORDER_JSON.as_bytes())),
    Ok(raw_response(200, FILLS_PAGE_JSON.as_bytes())),
    Ok(raw_response(200, STATS_JSON.as_bytes())),
  ]
}

#[test]
fn sync_client_executes_all_17_operations_and_verifies_signing_context() {
  let (signer, recorded) = RecordingSigner::new();
  let client = SyncHttpClient::official(Environment::Testnet, MockHttp::new(all_17_responses()))
    .with_signer(signer);

  let spec = client.execute(&GetOpenApiSpec).unwrap().into_body();
  assert_eq!(spec.as_str(), r#"{"openapi":"3.1.0"}"#);

  let status = client.execute(&GetStatus).unwrap().into_body();
  assert!(status.status().is_ok());

  let instruments = client.execute(&ListInstruments).unwrap().into_body();
  assert_eq!(instruments.len(), 1);
  assert_eq!(instruments.results()[0].symbol(), "BTC-PERP");

  let instrument = client
    .execute(&GetInstrument::new("BTC-PERP"))
    .unwrap()
    .into_body();
  assert_eq!(instrument.underlying(), "BTC");

  let tickers = client.execute(&ListTickers).unwrap().into_body();
  assert_eq!(tickers.len(), 1);

  let ticker = client
    .execute(&GetTicker::new("BTC-PERP"))
    .unwrap()
    .into_body();
  assert!(ticker.mark_price().is_some());

  let account = client.execute(&GetAccount).unwrap().into_body();
  assert_eq!(account.equity(), Decimal::from_str("12500.50").unwrap());

  let positions = client.execute(&ListPositions).unwrap().into_body();
  assert_eq!(positions.len(), 1);
  assert!(positions.results()[0].is_long());

  let position = client
    .execute(&GetPosition::new("BTC-PERP"))
    .unwrap()
    .into_body();
  assert_eq!(position.margin_mode(), MarginMode::Cross);

  let limit_body = PlaceOrderBody::from(
    PlaceLimitOrder::new(
      "BTC-PERP",
      Side::Buy,
      Decimal::from_str("0.25").unwrap(),
      Decimal::from(90_000u32),
      TriggerBy::Mark,
      Some(Decimal::from_str("0.01").unwrap()),
    )
    .with_stop_loss(ChildOrderBody::new(
      Decimal::from(80_000u32),
      TriggerBy::Mark,
      None,
    )),
  );
  let placed_resp = client.execute(&PlaceOrder::new(limit_body)).unwrap();
  assert_eq!(placed_resp.status(), StatusCode::ACCEPTED);
  let placed = placed_resp.into_body();
  assert_eq!(placed.len(), 1);
  assert_eq!(placed.placed()[0].status(), &OrderStatus::Filled);

  let cid = ClientOrderId::new("bot:ord-1").unwrap();
  let oid = OrderId::from_str("550e8400-e29b-41d4-a716-446655440000").unwrap();

  assert_eq!(
    client
      .execute(&ListOrders::all())
      .unwrap()
      .into_body()
      .len(),
    1
  );
  assert_eq!(
    client
      .execute(&ListOrders::new(ListOrdersQuery::from(Symbol::from(
        "BTC-PERP"
      ))))
      .unwrap()
      .into_body()
      .len(),
    1
  );
  assert_eq!(
    client
      .execute(&ListOrders::new(ListOrdersQuery::from(cid.clone())))
      .unwrap()
      .into_body()
      .len(),
    1
  );

  let c1 = client
    .execute(&CancelOrder::new(CancelOrderTarget::OrderId(oid)))
    .unwrap()
    .into_body();
  assert_eq!(c1.status(), &OrderStatus::Filled);
  let c2 = client
    .execute(&CancelOrder::new(CancelOrderTarget::ClientOrderId(cid)))
    .unwrap()
    .into_body();
  assert_eq!(c2.status(), &OrderStatus::Filled);

  assert_eq!(
    client
      .execute(&CancelOrders::all())
      .unwrap()
      .into_body()
      .len(),
    1
  );
  assert_eq!(
    client
      .execute(&CancelOrders::new(CancelOrdersTarget::from(Symbol::from(
        "BTC-PERP"
      ))))
      .unwrap()
      .into_body()
      .len(),
    1
  );

  let start = Timestamp::from_millisecond(1_790_000_000_000).unwrap();
  let end = Timestamp::from_millisecond(1_790_000_060_000).unwrap();
  let query = HistoryQuery::default()
    .with_symbol("BTC-PERP")
    .with_start(start)
    .with_end(end)
    .with_limit(100)
    .with_cursor(Cursor::from("cur+1/2"));
  let history = client
    .execute(&ListOrderHistory::new(query.clone()))
    .unwrap()
    .into_body();
  assert_eq!(history.len(), 1);

  let order = client.execute(&GetOrder::new(oid)).unwrap().into_body();
  assert_eq!(order.status(), &OrderStatus::Filled);

  let fills = client.execute(&ListFills::new(query)).unwrap().into_body();
  assert_eq!(fills.len(), 1);
  assert_eq!(fills.results()[0].trade_type(), &TradeType::Trade);
  assert_eq!(fills.next_cursor().unwrap(), "cursor_older");

  let stats = client.execute(&GetMarketStats).unwrap().into_body();
  assert_eq!(stats.num_markets(), 600);

  // Verify 20 authenticated requests were signed and the 21st (GetMarketStats) was unauthenticated.
  let signs = recorded.lock().unwrap();
  assert_eq!(signs.len(), 20);
  assert!(signs.iter().all(|s| s.environment == Environment::Testnet));

  // Verify Trade + replay_guarded on PlaceOrder, CancelOrder, CancelOrders.
  let place_sign = &signs[9];
  assert_eq!(place_sign.method, HttpMethod::Post);
  assert_eq!(place_sign.path_and_query, "/v1/orders");
  assert_eq!(place_sign.scope, AuthScope::Trade);
  assert!(place_sign.replay_guarded);
  assert!(String::from_utf8_lossy(&place_sign.body).contains(r#""max_slippage":null"#));

  for idx in [13, 14, 15, 16] {
    assert_eq!(signs[idx].method, HttpMethod::Delete);
    assert_eq!(signs[idx].scope, AuthScope::Trade);
    assert!(signs[idx].replay_guarded);
    assert!(signs[idx].body.is_empty());
  }

  let reqs = client.into_transport().take_requests();
  assert_eq!(reqs.len(), 21);
  assert_eq!(
    reqs[9]
      .headers()
      .get(CONTENT_TYPE)
      .unwrap()
      .to_str()
      .unwrap(),
    "application/json"
  );
  assert_eq!(
    reqs[20].url(),
    "https://omni-client-api.prod.ap-northeast-1.variational.io/metadata/v2/stats"
  );
  assert!(reqs[20].headers().is_empty());
}

#[test]
fn async_client_executes_all_17_operations_with_explicit_and_configured_signers() {
  let (signer, recorded) = RecordingSigner::new();
  let client = AsyncHttpClient::official(Environment::Mainnet, MockHttp::new(all_17_responses()))
    .with_signer(signer);

  assert_eq!(
    block_on(client.execute(&GetOpenApiSpec))
      .unwrap()
      .into_body()
      .as_str(),
    r#"{"openapi":"3.1.0"}"#
  );
  assert!(
    block_on(client.execute(&GetStatus))
      .unwrap()
      .into_body()
      .status()
      .is_ok()
  );
  assert_eq!(
    block_on(client.execute(&ListInstruments))
      .unwrap()
      .into_body()
      .len(),
    1
  );
  assert_eq!(
    block_on(client.execute(&GetInstrument::new("BTC-PERP")))
      .unwrap()
      .into_body()
      .symbol(),
    "BTC-PERP"
  );
  assert_eq!(
    block_on(client.execute(&ListTickers))
      .unwrap()
      .into_body()
      .len(),
    1
  );
  assert!(
    block_on(client.execute(&GetTicker::new("BTC-PERP")))
      .unwrap()
      .into_body()
      .mark_price()
      .is_some()
  );
  assert_eq!(
    block_on(client.execute(&GetAccount))
      .unwrap()
      .into_body()
      .equity(),
    Decimal::from_str("12500.50").unwrap()
  );
  assert_eq!(
    block_on(client.execute(&ListPositions))
      .unwrap()
      .into_body()
      .len(),
    1
  );
  assert!(
    block_on(client.execute(&GetPosition::new("BTC-PERP")))
      .unwrap()
      .into_body()
      .is_long()
  );

  let market_body = PlaceOrderBody::Market(PlaceMarketOrder::new(
    "BTC-PERP",
    Side::Buy,
    Decimal::from_str("0.25").unwrap(),
    Decimal::from_str("0.01").unwrap(),
  ));
  let placed_resp = block_on(client.execute(&PlaceOrder::new(market_body))).unwrap();
  assert_eq!(placed_resp.status(), StatusCode::ACCEPTED);
  assert_eq!(placed_resp.into_body().len(), 1);

  let cid = ClientOrderId::new("bot:ord-1").unwrap();
  let oid = OrderId::from_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
  assert_eq!(
    block_on(client.execute(&ListOrders::all()))
      .unwrap()
      .into_body()
      .len(),
    1
  );
  assert_eq!(
    block_on(
      client.execute(&ListOrders::new(ListOrdersQuery::from(Symbol::from(
        "BTC-PERP"
      ))))
    )
    .unwrap()
    .into_body()
    .len(),
    1
  );
  assert_eq!(
    block_on(client.execute(&ListOrders::new(ListOrdersQuery::from(cid.clone()))))
      .unwrap()
      .into_body()
      .len(),
    1
  );
  assert_eq!(
    block_on(client.execute(&CancelOrder::new(CancelOrderTarget::OrderId(oid))))
      .unwrap()
      .into_body()
      .status(),
    &OrderStatus::Filled
  );
  assert_eq!(
    block_on(client.execute(&CancelOrder::new(CancelOrderTarget::ClientOrderId(cid))))
      .unwrap()
      .into_body()
      .status(),
    &OrderStatus::Filled
  );
  assert_eq!(
    block_on(client.execute(&CancelOrders::all()))
      .unwrap()
      .into_body()
      .len(),
    1
  );
  assert_eq!(
    block_on(
      client.execute(&CancelOrders::new(CancelOrdersTarget::from(Symbol::from(
        "BTC-PERP"
      ))))
    )
    .unwrap()
    .into_body()
    .len(),
    1
  );
  assert_eq!(
    block_on(client.execute(&ListOrderHistory::default()))
      .unwrap()
      .into_body()
      .len(),
    1
  );
  assert_eq!(
    block_on(client.execute(&GetOrder::new(oid)))
      .unwrap()
      .into_body()
      .status(),
    &OrderStatus::Filled
  );
  assert_eq!(
    block_on(client.execute(&ListFills::default()))
      .unwrap()
      .into_body()
      .len(),
    1
  );
  assert_eq!(
    block_on(client.execute(&GetMarketStats))
      .unwrap()
      .into_body()
      .num_markets(),
    600
  );

  assert_eq!(recorded.lock().unwrap().len(), 20);
  let reqs = client.into_transport().take_requests();
  assert_eq!(reqs.len(), 21);
  assert_eq!(
    reqs[0].url(),
    "https://api.omni.variational.io/v1/openapi.json"
  );
}

#[test]
fn custom_codecs_clock_skew_recovery_and_structured_errors() {
  let (signer, recorded) = RecordingSigner::new();
  let codec = CountingCodec::new();

  let mut rate_headers = HeaderMap::new();
  rate_headers.insert(
    HeaderName::from_static("x-ratelimit-limit"),
    HeaderValue::from_static("60"),
  );
  rate_headers.insert(
    HeaderName::from_static("x-ratelimit-remaining"),
    HeaderValue::from_static("0"),
  );
  rate_headers.insert(
    HeaderName::from_static("retry-after"),
    HeaderValue::from_static("2"),
  );

  let mock = MockHttp::new(vec![
    // 1. 401 timestamp_out_of_window with server_time_ms
    Ok(raw_response(
      401,
      br#"{"error_code":"timestamp_out_of_window","error_message":"clock skew","server_time_ms":1790000010000}"#,
    )),
    // 2. Retry succeeded with adjusted clock
    Ok(raw_response(200, br#"{"status":"ok"}"#)),
    // 3. 403 ip_not_allowed
    Ok(raw_response(
      403,
      br#"{"error_code":"ip_not_allowed","error_message":"beta allowlist"}"#,
    )),
    // 4. 409 replayed_request
    Ok(raw_response(
      409,
      br#"{"error_code":"replayed_request","error_message":"replayed"}"#,
    )),
    // 5. 429 rate_limited with headers
    Ok(RawHttpResponse::new(
      StatusCode::TOO_MANY_REQUESTS,
      Version::HTTP_11,
      rate_headers,
      br#"{"error_code":"rate_limited","error_message":"slow down","retry_after_ms":2000}"#.to_vec(),
    )),
    // 6. 504 outcome_unknown
    Ok(raw_response(
      504,
      br#"{"error_code":"outcome_unknown","error_message":"gateway timeout"}"#,
    )),
    // 7. 502 HTML non-JSON gateway error
    Ok(raw_response(502, b"<html>502 Bad Gateway</html>")),
    // 8. 200 invalid UTF-8 on GetOpenApiSpec
    Ok(raw_response(200, &[0xFF, 0xFE])),
    // 9. 200 malformed JSON
    Ok(raw_response(200, b"{not json}")),
    // 10. execute_signed on public GetMarketStats (skips signing)
    Ok(raw_response(200, STATS_JSON.as_bytes())),
    // 11. execute_signed_with_codec on PlaceOrder
    Ok(raw_response(
      202,
      format!(r#"{{"placed":[{ORDER_JSON}]}}"#).as_bytes(),
    )),
    // 12. execute_signed on authenticated GetStatus
    Ok(raw_response(200, br#"{"status":"ok"}"#)),
  ]);

  let mut client = SyncHttpClient::official(Environment::Mainnet, mock).with_signer(signer);

  // 1. 401 clock skew -> adjust clock -> retry succeeds.
  let err_skew = client.execute_with_codec(&GetStatus, &codec).unwrap_err();
  match err_skew {
    HttpClientError::Decode(failed) => {
      assert_eq!(failed.response().status_code(), 401);
      let err = failed.error();
      assert!(err.is_timestamp_out_of_window());
      assert_eq!(err.http_status(), Some(401));
      let server_time = err.server_time_ms().unwrap();
      assert_eq!(server_time, 1_790_000_010_000);
      client
        .clock_mut()
        .adjust_from_server_time_ms(1_790_000_000_000, server_time);
      assert_eq!(client.clock().offset_ms(), 10_000);
    }
    other => panic!("expected Decode error, got {other:?}"),
  }
  assert!(
    client
      .execute_with_codec(&GetStatus, &codec)
      .unwrap()
      .into_body()
      .status()
      .is_ok()
  );

  // 3..9 structured and non-structured decode errors.
  let err_ip = client.execute(&GetStatus).unwrap_err();
  assert!(
    matches!(err_ip, HttpClientError::Decode(f) if f.error().is_ip_not_allowed() && f.response().status_code() == 403)
  );

  let err_replay = client.execute(&GetStatus).unwrap_err();
  assert!(
    matches!(err_replay, HttpClientError::Decode(f) if f.error().is_replayed_request() && f.response().status_code() == 409)
  );

  let err_rate = client.execute(&GetStatus).unwrap_err();
  match err_rate {
    HttpClientError::Decode(failed) => {
      assert_eq!(failed.response().status(), StatusCode::TOO_MANY_REQUESTS);
      assert_eq!(
        failed.response().retry_after(),
        Some(Duration::from_secs(2))
      );
      let rl = parse_rate_limit_headers(failed.response().headers());
      assert_eq!(rl.limit(), Some(60));
      assert_eq!(rl.remaining(), Some(0));
      assert_eq!(rl.retry_after(), Some(Duration::from_secs(2)));
      assert!(failed.error().is_rate_limited());
      assert_eq!(failed.error().retry_after_ms(), Some(2000));
    }
    other => panic!("expected Decode error, got {other:?}"),
  }

  let err_unknown = client.execute(&GetStatus).unwrap_err();
  assert!(matches!(
    err_unknown,
    HttpClientError::Decode(f)
      if f.error().is_outcome_unknown()
        && f.error().error_code() == Some(&ErrorCode::OutcomeUnknown)
        && f.response().status_code() == 504
  ));

  let err_html = client.execute(&GetStatus).unwrap_err();
  assert!(matches!(
    err_html,
    HttpClientError::Decode(f)
      if f.error().is_http_status()
        && f.error().http_status() == Some(502)
        && f.response().body() == b"<html>502 Bad Gateway</html>"
  ));

  let err_utf8 = client.execute(&GetOpenApiSpec).unwrap_err();
  assert!(matches!(
    err_utf8,
    HttpClientError::Decode(f)
      if f.error().is_invalid_utf8() && f.response().body() == [0xFF, 0xFE]
  ));

  let err_json = client.execute(&GetStatus).unwrap_err();
  assert!(matches!(
    err_json,
    HttpClientError::Decode(f)
      if f.error().is_json()
        && f.response().status_code() == 200
        && f.response().body() == b"{not json}"
  ));

  // 10. execute_signed on public GetMarketStats skips signing even with failing signer.
  let failing = RecordingSigner::failing();
  assert_eq!(
    client
      .execute_signed(&GetMarketStats, &failing)
      .unwrap()
      .into_body()
      .num_markets(),
    600
  );

  // 11. execute_signed_with_codec invokes custom codec encode & decode and attaches exact timestamp.
  let (per_call_signer, per_call_recorded) = RecordingSigner::new();
  let place = PlaceOrder::new(PlaceOrderBody::Market(PlaceMarketOrder::new(
    "BTC-PERP",
    Side::Buy,
    Decimal::from_str("0.25").unwrap(),
    Decimal::from_str("0.01").unwrap(),
  )));
  let placed = client
    .execute_signed_with_codec(&place, &codec, 1_790_000_000_777, &per_call_signer)
    .unwrap()
    .into_body();
  assert_eq!(placed.len(), 1);
  assert_eq!(codec.encodes.load(Ordering::Relaxed), 1);
  assert_eq!(codec.decodes.load(Ordering::Relaxed), 3);
  assert_eq!(
    per_call_recorded.lock().unwrap()[0].timestamp_ms,
    1_790_000_000_777
  );

  // 12. execute_signed on authenticated GetStatus signs with client's adjusted clock.
  assert!(
    client
      .execute_signed(&GetStatus, &per_call_signer)
      .unwrap()
      .into_body()
      .status()
      .is_ok()
  );
  assert_eq!(per_call_recorded.lock().unwrap().len(), 2);

  // Oversize body encode error before any signing or I/O.
  let oversize = client
    .execute_signed_with_codec(&place, &OversizeCodec, 1_790_000_000_777, &per_call_signer)
    .unwrap_err();
  assert!(oversize.is_encode());
  assert!(!oversize.to_string().is_empty());
  assert!(matches!(oversize, HttpClientError::Encode(e) if e.is_body_too_large()));

  // Invalid HistoryQuery encode errors (limit 0, limit 501, start > end, empty cursor).
  assert!(
    client
      .execute(&ListFills::new(HistoryQuery::default().with_limit(0)))
      .unwrap_err()
      .is_encode()
  );
  assert!(
    client
      .execute(&ListOrderHistory::new(
        HistoryQuery::default().with_limit(501)
      ))
      .unwrap_err()
      .is_encode()
  );
  assert!(
    client
      .execute(&ListFills::new(
        HistoryQuery::default()
          .with_start(Timestamp::from_millisecond(2_000).unwrap())
          .with_end(Timestamp::from_millisecond(1_000).unwrap()),
      ))
      .unwrap_err()
      .is_encode()
  );
  assert!(
    client
      .execute(&ListFills::new(
        HistoryQuery::default().with_cursor(Cursor::from("")),
      ))
      .unwrap_err()
      .is_encode()
  );

  // Huge negative clock offset triggers SigningError::NegativeTimestamp on both execute and execute_signed.
  let neg_clock_client = SyncHttpClient::official(Environment::Mainnet, MockHttp::new(vec![]))
    .with_signer(RecordingSigner::new().0)
    .with_clock_offset_ms(i64::MIN);
  assert!(
    neg_clock_client
      .execute(&GetStatus)
      .unwrap_err()
      .is_signing()
  );
  assert!(
    neg_clock_client
      .execute_signed(&GetStatus, &per_call_signer)
      .unwrap_err()
      .is_signing()
  );
  assert!(
    neg_clock_client
      .execute_signed_at(&GetStatus, -5, &per_call_signer)
      .unwrap_err()
      .is_signing()
  );

  // Async mirror of custom codec, negative clock offset, failing signer, and public execute_signed.
  let async_codec = CountingCodec::new();
  let async_mock = MockHttp::new(vec![
    Ok(raw_response(200, br#"{"status":"ok"}"#)),
    Ok(raw_response(200, STATS_JSON.as_bytes())),
    Ok(raw_response(
      202,
      format!(r#"{{"placed":[{ORDER_JSON}]}}"#).as_bytes(),
    )),
  ]);
  let async_client = AsyncHttpClient::official(Environment::Testnet, async_mock)
    .with_signer(RecordingSigner::new().0);
  assert!(
    block_on(async_client.execute_with_codec(&GetStatus, &async_codec))
      .unwrap()
      .into_body()
      .status()
      .is_ok()
  );
  assert_eq!(
    block_on(async_client.execute_signed(&GetMarketStats, &failing))
      .unwrap()
      .into_body()
      .num_markets(),
    600
  );
  assert_eq!(
    block_on(async_client.execute_signed_with_codec(
      &place,
      &async_codec,
      1_790_000_000_888,
      &per_call_signer,
    ))
    .unwrap()
    .into_body()
    .len(),
    1
  );
  assert_eq!(async_codec.encodes.load(Ordering::Relaxed), 1);
  assert_eq!(async_codec.decodes.load(Ordering::Relaxed), 2);

  let async_neg = AsyncHttpClient::official(Environment::Testnet, MockHttp::new(vec![]))
    .with_signer(RecordingSigner::new().0)
    .with_clock_offset_ms(i64::MIN);
  assert!(
    block_on(async_neg.execute(&GetStatus))
      .unwrap_err()
      .is_signing()
  );
  assert!(
    block_on(async_neg.execute_signed(&GetStatus, &per_call_signer))
      .unwrap_err()
      .is_signing()
  );
  assert!(
    block_on(async_neg.execute_signed_with_codec(
      &place,
      &OversizeCodec,
      1_790_000_000_888,
      &per_call_signer,
    ))
    .unwrap_err()
    .is_encode()
  );
  let async_bad_signer = AsyncHttpClient::official(Environment::Testnet, MockHttp::new(vec![]))
    .with_signer(RecordingSigner::failing());
  assert!(
    block_on(async_bad_signer.execute(&GetStatus))
      .unwrap_err()
      .is_signing()
  );

  assert_eq!(recorded.lock().unwrap().len(), 9);
}

#[test]
fn raw_request_headers_rate_limit_budget_and_transport_options() {
  let endpoints = Endpoints::mainnet();
  let mut req = EncodedRequest::new(
    EndpointHost::OmniApi,
    HttpMethod::Get,
    "/v1/status",
    EncodedBody::Empty,
    AuthScope::Read,
    false,
    1,
  );
  let (signer, _) = RecordingSigner::new();
  req
    .sign_with(Environment::Mainnet, 1_790_000_000_000, &signer)
    .unwrap();
  let raw = build_raw_request(&endpoints, req).unwrap();
  assert_eq!(raw.url(), "https://api.omni.variational.io/v1/status");
  assert_eq!(
    raw
      .headers()
      .get(X_VARIATIONAL_KEY_HEADER)
      .unwrap()
      .to_str()
      .unwrap(),
    TEST_PUBKEY
  );
  assert_eq!(
    raw
      .headers()
      .get(X_REQUEST_TIMESTAMP_MS_HEADER)
      .unwrap()
      .to_str()
      .unwrap(),
    "1790000000000"
  );
  assert!(
    raw
      .headers()
      .get(X_VARIATIONAL_SIGNATURE_HEADER)
      .unwrap()
      .is_sensitive()
  );
  assert!(!format!("{raw:?}").contains(TEST_SIG));

  let mut hdrs = HeaderMap::new();
  hdrs.insert(
    HeaderName::from_static("x-ratelimit-limit"),
    HeaderValue::from_static("60"),
  );
  hdrs.insert(
    HeaderName::from_static("x-ratelimit-remaining"),
    HeaderValue::from_static("45"),
  );
  hdrs.insert(
    HeaderName::from_static("x-ratelimit-reset"),
    HeaderValue::from_static("1790000060"),
  );
  hdrs.insert(
    HeaderName::from_static("x-request-id"),
    HeaderValue::from_static("req-cov-1"),
  );
  let resp = RawHttpResponse::new(StatusCode::OK, Version::HTTP_11, hdrs, Vec::new());
  let rl = parse_rate_limit_headers(resp.headers());
  assert_eq!(rl.limit(), Some(60));
  assert_eq!(rl.remaining(), Some(45));
  assert_eq!(rl.request_id().unwrap().as_str(), "req-cov-1");
  let mut budget = RateLimitBudget::default();
  budget.sync_from_headers(1_790_000_000_000, &rl);
  assert_eq!(budget.remaining(1_790_000_000_000), 45);

  #[cfg(feature = "ureq")]
  {
    let opts = HttpClientOptions::new()
      .with_timeout(Duration::from_secs(10))
      .with_connect_timeout(Duration::from_secs(3))
      .with_user_agent("varcurl-cov/1.0")
      .try_with_header("x-test", "1")
      .unwrap();
    let client = varcurl::UreqHttpClient::from_options(
      &EndpointOptions::official(Environment::Mainnet),
      &opts,
    )
    .unwrap();
    assert_eq!(client.endpoints().environment(), Environment::Mainnet);
    let empty_ua = HttpClientOptions::new().with_user_agent("   ");
    assert!(
      varcurl::UreqHttpClient::from_options(
        &EndpointOptions::official(Environment::Mainnet),
        &empty_ua,
      )
      .unwrap_err()
      .is_options()
    );
  }

  #[cfg(feature = "reqwest")]
  {
    let opts = HttpClientOptions::new()
      .with_timeout(Duration::from_secs(10))
      .with_connect_timeout(Duration::from_secs(3))
      .with_user_agent("varcurl-cov/1.0")
      .try_with_header("x-test", "1")
      .unwrap();
    let client = varcurl::ReqwestHttpClient::from_options(
      &EndpointOptions::official(Environment::Testnet),
      &opts,
    )
    .unwrap();
    assert_eq!(client.endpoints().environment(), Environment::Testnet);
    let empty_ua = HttpClientOptions::new().with_user_agent("   ");
    assert!(
      varcurl::ReqwestHttpClient::from_options(
        &EndpointOptions::official(Environment::Testnet),
        &empty_ua,
      )
      .unwrap_err()
      .is_options()
    );
  }
}

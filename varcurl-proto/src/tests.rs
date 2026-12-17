use crate::{
  AuthScope, ClockOffsetTracker, EMPTY_BODY_SHA256_HEX, Environment, HttpMethod,
  LEGACY_STATS_BASE_URL, MAINNET_BASE_URL, MAX_CLOCK_AHEAD_MS, MAX_CLOCK_BEHIND_MS,
  MAX_ORDER_BODY_BYTES, RateLimitConfig, SIGNING_SCHEME, TESTNET_BASE_URL, VERSION,
};

#[test]
fn version_and_network_constants() {
  assert!(!VERSION.is_empty());
  assert_eq!(Environment::Mainnet.as_str(), "mainnet");
  assert_eq!(Environment::Testnet.as_str(), "testnet");
  assert_eq!(Environment::Mainnet.base_url(), MAINNET_BASE_URL);
  assert_eq!(Environment::Testnet.base_url(), TESTNET_BASE_URL);
  assert_eq!(
    Environment::Mainnet.legacy_stats_url(),
    LEGACY_STATS_BASE_URL
  );
  assert_eq!(SIGNING_SCHEME, "variational-omni-api/v1");
  assert_eq!(EMPTY_BODY_SHA256_HEX.len(), 64);
  assert_eq!(MAX_ORDER_BODY_BYTES, 65_536);
  assert!(!AuthScope::Public.requires_auth());
  assert!(AuthScope::Read.requires_auth());
  assert!(AuthScope::Trade.requires_auth());
  assert_eq!(HttpMethod::Get.as_str(), "GET");
  assert_eq!(HttpMethod::Post.as_str(), "POST");
  assert_eq!(HttpMethod::Delete.as_str(), "DELETE");
  assert_eq!(RateLimitConfig::default().max_weight(), 60);
  assert_eq!(RateLimitConfig::default().window_ms(), 60_000);
}

#[test]
fn clock_offset_tracker_asymmetric_window_and_sync() {
  let server = 1_790_000_000_000_i64;
  assert!(ClockOffsetTracker::is_within_window(server, server));
  assert!(ClockOffsetTracker::is_within_window(
    server - MAX_CLOCK_BEHIND_MS,
    server
  ));
  assert!(ClockOffsetTracker::is_within_window(
    server + MAX_CLOCK_AHEAD_MS,
    server
  ));
  assert!(!ClockOffsetTracker::is_within_window(
    server - MAX_CLOCK_BEHIND_MS - 1,
    server
  ));
  assert!(!ClockOffsetTracker::is_within_window(
    server + MAX_CLOCK_AHEAD_MS + 1,
    server
  ));

  let mut tracker = ClockOffsetTracker::new();
  assert_eq!(tracker.offset_ms(), 0);
  let local = server - 7_500;
  assert_eq!(tracker.adjust_from_server_time_ms(local, server), 7_500);
  assert_eq!(tracker.adjusted_timestamp_ms(local), server);
  assert_eq!(
    ClockOffsetTracker::recommended_fill_poll_start_ms(server),
    server - 10_000
  );
  tracker.reset();
  assert_eq!(tracker.offset_ms(), 0);
  let seeded = ClockOffsetTracker::with_offset_ms(-250);
  assert_eq!(seeded.offset_ms(), -250);
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod alloc_tests {
  use core::time::Duration;
  use std::format;

  use crate::{
    BodySha256Hex, EMPTY_BODY_SHA256_HEX, EndpointHost, EndpointOptions, EndpointUrlError,
    Endpoints, Environment, HttpMethod, InvalidHexCredentialError, PublicKeyHex, RateLimitBudget,
    RateLimitConfig, RateLimitHeaders, RequestSigner, SignRequestContext, SignatureHex,
    SignedHeaders, SigningError, build_canonical_signing_message,
    build_canonical_signing_message_raw,
    http::{EncodedBody, EncodedRequest},
    network::{AuthScope, X_REQUEST_TIMESTAMP_MS_HEADER, X_VARIATIONAL_KEY_HEADER},
  };

  const VECTOR_PUBKEY: &str = "0x17cb79fb2b4120f2b1ec65e4198d6e08b28e813feb01e4a400839b85e18080ce";
  const VECTOR_SIG_TESTNET: &str = "0x220cd5edab6547e74fb79110fe4c2fcd9a6cbd014ce96874d5c527d3d2a51010d3712df3af73ec76d7223b8a8c16567613b6f658d3db2dfeed75d79d2d5f790f";

  struct StaticTestSigner {
    key: PublicKeyHex,
    sig: SignatureHex,
  }

  impl RequestSigner for StaticTestSigner {
    fn public_key(&self) -> &PublicKeyHex {
      &self.key
    }

    fn sign_request(&self, ctx: &SignRequestContext<'_>) -> Result<SignedHeaders, SigningError> {
      SignedHeaders::new(self.key.clone(), ctx.timestamp_ms(), self.sig.clone())
    }
  }

  #[test]
  fn canonical_signing_message_matches_official_vector_inputs() {
    let key = PublicKeyHex::parse(VECTOR_PUBKEY).unwrap();
    let msg_test = build_canonical_signing_message_raw(
      "test",
      &key,
      1_790_000_000_123,
      HttpMethod::Get,
      "/v1/orders?limit=10&symbol=BTC-PERP",
      &BodySha256Hex::empty(),
    );
    assert_eq!(
      msg_test,
      format!(
        "variational-omni-api/v1\ntest\n{VECTOR_PUBKEY}\n1790000000123\nGET\n/v1/orders?limit=10&symbol=BTC-PERP\n{EMPTY_BODY_SHA256_HEX}"
      )
    );
    assert!(!msg_test.ends_with('\n'));
    assert_eq!(msg_test.lines().count(), 7);

    let msg_testnet = build_canonical_signing_message(
      Environment::Testnet,
      &key,
      1_790_000_000_123,
      HttpMethod::Get,
      "/v1/orders?limit=10&symbol=BTC-PERP",
      &BodySha256Hex::empty(),
    );
    assert!(msg_testnet.starts_with("variational-omni-api/v1\ntestnet\n"));
  }

  #[test]
  fn hex_credential_validation_and_redacted_debug() {
    assert_eq!(
      PublicKeyHex::parse("17cb"),
      Err(InvalidHexCredentialError::MissingPrefix)
    );
    assert_eq!(
      PublicKeyHex::parse("0x1234"),
      Err(InvalidHexCredentialError::InvalidLength)
    );
    assert_eq!(
      PublicKeyHex::parse(&VECTOR_PUBKEY.to_ascii_uppercase().replace("0X", "0x")),
      Err(InvalidHexCredentialError::UppercaseNotAllowed)
    );

    let key = PublicKeyHex::from_raw_bytes(&[0xAB; 32]);
    assert_eq!(key.as_str().len(), PublicKeyHex::HEX_LEN);
    assert!(key.as_str().starts_with("0xabab"));
    let raw_sig = SignatureHex::from_raw_bytes(&[0xCD; 64]);
    assert_eq!(raw_sig.as_str().len(), SignatureHex::HEX_LEN);
    assert!(raw_sig.as_str().starts_with("0xcdcd"));
    let raw_digest = BodySha256Hex::from_digest_bytes(&[0x0F; 32]);
    assert_eq!(raw_digest.as_str().len(), BodySha256Hex::HEX_LEN);
    assert!(raw_digest.as_str().starts_with("0f0f"));

    let sig =
      SignatureHex::parse(&VECTOR_SIG_TESTNET.to_ascii_uppercase().replace("0X", "0x")).unwrap();
    assert_eq!(sig.as_str(), VECTOR_SIG_TESTNET);
    assert!(format!("{sig:?}").contains("[REDACTED]"));

    let signed = SignedHeaders::new(
      PublicKeyHex::parse(VECTOR_PUBKEY).unwrap(),
      1_790_000_000_123,
      sig.clone(),
    )
    .unwrap();
    assert!(format!("{signed:?}").contains("[REDACTED]"));
    let pairs = signed.header_pairs();
    assert_eq!(pairs[0].0, X_VARIATIONAL_KEY_HEADER);
    assert_eq!(pairs[0].1, VECTOR_PUBKEY);
    assert_eq!(pairs[1].0, X_REQUEST_TIMESTAMP_MS_HEADER);
    assert_eq!(pairs[1].1, "1790000000123");

    assert_eq!(
      SignedHeaders::new(PublicKeyHex::parse(VECTOR_PUBKEY).unwrap(), -1, sig),
      Err(SigningError::NegativeTimestamp)
    );

    let mut req = EncodedRequest::new(
      EndpointHost::OmniApi,
      HttpMethod::Get,
      "/v1/status",
      EncodedBody::Empty,
      AuthScope::Read,
      false,
      1,
    );
    let signer = StaticTestSigner {
      key: PublicKeyHex::parse(VECTOR_PUBKEY).unwrap(),
      sig: SignatureHex::parse(VECTOR_SIG_TESTNET).unwrap(),
    };
    req
      .sign_with(Environment::Testnet, 1_790_000_000_123, &signer)
      .unwrap();
    assert_eq!(req.headers().len(), 3);
  }

  #[test]
  fn endpoints_validation_and_resolution() {
    let default_ep = Endpoints::default();
    assert_eq!(default_ep.environment(), Environment::Mainnet);
    assert_eq!(
      default_ep
        .resolve_url(EndpointHost::OmniApi, "/v1/status")
        .as_str(),
      "https://api.omni.variational.io/v1/status"
    );
    assert_eq!(
      default_ep
        .resolve_url(EndpointHost::LegacyStats, "/metadata/v2/stats")
        .as_str(),
      "https://omni-client-api.prod.ap-northeast-1.variational.io/metadata/v2/stats"
    );

    let custom = EndpointOptions::official(Environment::Testnet)
      .with_rest_base_url("http://127.0.0.1:8080/")
      .with_legacy_stats_base_url("https://stats.example.com/")
      .resolve()
      .unwrap();
    assert_eq!(custom.rest_base_url(), "http://127.0.0.1:8080");
    assert_eq!(custom.legacy_stats_base_url(), "https://stats.example.com");
    assert_eq!(custom.rest_endpoint().as_str(), "http://127.0.0.1:8080");
    assert_eq!(
      custom.legacy_stats_endpoint().as_str(),
      "https://stats.example.com"
    );
    assert_eq!(
      custom.base_url_for(EndpointHost::OmniApi),
      "http://127.0.0.1:8080"
    );
    assert_eq!(
      EndpointOptions::default().resolve().unwrap(),
      Endpoints::mainnet()
    );
    assert_eq!(
      Endpoints::testnet().rest_base_url(),
      "https://api.omni.testnet.variational.io"
    );
    assert_eq!(
      custom
        .resolve_url(EndpointHost::OmniApi, "/v1/orders")
        .as_str(),
      "http://127.0.0.1:8080/v1/orders"
    );

    let bad = EndpointOptions::default()
      .with_rest_base_url("ftp://bad.host")
      .resolve()
      .unwrap_err();
    assert_eq!(bad.reason(), EndpointUrlError::UnsupportedScheme);

    let bad_query = EndpointOptions::default()
      .with_legacy_stats_base_url("https://example.com?foo=bar")
      .resolve()
      .unwrap_err();
    assert_eq!(bad_query.reason(), EndpointUrlError::QueryNotAllowed);
  }

  #[test]
  fn rate_limit_headers_and_sliding_budget_sync() {
    let parsed = RateLimitHeaders::parse([
      ("X-RateLimit-Limit", "60"),
      ("x-ratelimit-remaining", "15"),
      ("x-ratelimit-reset", "1790000060"),
      ("Retry-After", "5"),
      ("X-Request-Id", "req-abc-123"),
    ]);
    assert_eq!(parsed.limit(), Some(60));
    assert_eq!(parsed.remaining(), Some(15));
    assert_eq!(parsed.reset_epoch_secs(), Some(1_790_000_060));
    assert_eq!(parsed.retry_after(), Some(Duration::from_secs(5)));
    assert_eq!(parsed.request_id().unwrap().as_str(), "req-abc-123");

    let mut budget = RateLimitBudget::new(RateLimitConfig::new(10, 60_000));
    assert_eq!(budget.config(), RateLimitConfig::new(10, 60_000));
    assert_eq!(budget.remaining(1_000), 10);
    assert!(budget.can_acquire(1_000, 6));
    budget.try_acquire(1_000, 6).unwrap();
    assert_eq!(budget.used(1_000), 6);
    budget.try_acquire(2_000, 4).unwrap();
    assert_eq!(budget.remaining(2_000), 0);
    let wait = budget.try_acquire(2_000, 1).unwrap_err();
    assert_eq!(wait, Duration::from_millis(59_000));

    // After the first entry expires at t = 61_000 ms, 6 weight becomes free again.
    budget.prune(61_000);
    assert_eq!(budget.remaining(61_000), 6);
    budget.try_acquire(61_000, 5).unwrap();

    // Sync from authoritative server headers including retry-after cooldown.
    let mut synced = RateLimitBudget::default();
    synced.sync_from_headers(1_790_000_000_000, &parsed);
    assert_eq!(synced.remaining(1_790_000_000_000), 0);
    assert_eq!(
      synced.retry_after(1_790_000_000_000, 1),
      Some(Duration::from_secs(5))
    );
    assert_eq!(synced.remaining(1_790_000_005_000), 15);
  }
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
mod serde_tests {
  use core::str::FromStr as _;
  use std::string::String;

  use jiff::Timestamp;
  use varcurl_types::{
    ClientOrderId, Cursor, Decimal, OrderId, Side, Symbol,
    error::ErrorCode,
    order::{
      CancelOrderTarget, CancelOrdersTarget, HistoryQuery, ListOrdersQuery, PlaceMarketOrder,
      PlaceOrderBody,
    },
  };

  use crate::{
    AuthScope, DecodeError, DefaultJsonCodec, EncodeError, EndpointHost, HttpMethod,
    HttpOperation as _, JsonError, MAX_ORDER_BODY_BYTES,
    http::{
      CancelOrder, CancelOrders, GetAccount, GetInstrument, GetMarketStats, GetOpenApiSpec,
      GetOrder, GetPosition, GetStatus, GetTicker, JsonCodec, ListFills, ListInstruments,
      ListOrderHistory, ListOrders, ListPositions, ListTickers, PlaceOrder,
    },
  };

  struct OversizeCodec;

  impl JsonCodec for OversizeCodec {
    fn encode_vec<T: serde::Serialize + ?Sized>(
      &self,
      _value: &T,
    ) -> Result<std::vec::Vec<u8>, JsonError> {
      Ok(std::vec![b' '; MAX_ORDER_BODY_BYTES + 1])
    }

    fn decode_slice<T: serde::de::DeserializeOwned>(&self, bytes: &[u8]) -> Result<T, JsonError> {
      DefaultJsonCodec::default().decode_slice(bytes)
    }
  }

  #[test]
  fn encode_all_17_rest_operations() {
    let codec = DefaultJsonCodec::default();

    let openapi = GetOpenApiSpec.encode(&codec).unwrap();
    assert_eq!(openapi.method(), HttpMethod::Get);
    assert_eq!(openapi.path_and_query(), "/v1/openapi.json");
    assert_eq!(openapi.scope(), AuthScope::Read);
    assert!(!openapi.replay_guarded());

    let status = GetStatus.encode(&codec).unwrap();
    assert_eq!(status.path_and_query(), "/v1/status");

    let instruments = ListInstruments.encode(&codec).unwrap();
    assert_eq!(instruments.path_and_query(), "/v1/instruments");

    let instrument = GetInstrument::new("BTC-PERP").encode(&codec).unwrap();
    assert_eq!(instrument.path_and_query(), "/v1/instruments/BTC-PERP");

    let tickers = ListTickers.encode(&codec).unwrap();
    assert_eq!(tickers.path_and_query(), "/v1/tickers");

    let ticker = GetTicker::new("ETH-PERP").encode(&codec).unwrap();
    assert_eq!(ticker.path_and_query(), "/v1/tickers/ETH-PERP");

    let account = GetAccount.encode(&codec).unwrap();
    assert_eq!(account.path_and_query(), "/v1/account");

    let positions = ListPositions.encode(&codec).unwrap();
    assert_eq!(positions.path_and_query(), "/v1/positions");

    let position = GetPosition::new("BTC-PERP").encode(&codec).unwrap();
    assert_eq!(position.path_and_query(), "/v1/positions/BTC-PERP");

    let place_body = PlaceOrderBody::Market(PlaceMarketOrder::new(
      "BTC-PERP",
      Side::Buy,
      Decimal::from_str("0.25").unwrap(),
      Decimal::from_str("0.01").unwrap(),
    ));
    let place = PlaceOrder::new(place_body.clone()).encode(&codec).unwrap();
    assert_eq!(place.method(), HttpMethod::Post);
    assert_eq!(place.path_and_query(), "/v1/orders");
    assert_eq!(place.scope(), AuthScope::Trade);
    assert!(place.replay_guarded());
    assert_eq!(place.content_type(), Some("application/json"));
    assert!(String::from_utf8_lossy(place.body().as_bytes()).contains("\"type\":\"market\""));

    let too_big = PlaceOrder::new(place_body)
      .encode(&OversizeCodec)
      .unwrap_err();
    assert!(too_big.is_body_too_large());

    let list_all = ListOrders::all().encode(&codec).unwrap();
    assert_eq!(list_all.path_and_query(), "/v1/orders");

    let list_sym = ListOrders::new(ListOrdersQuery::from(Symbol::from("BTC-PERP")))
      .encode(&codec)
      .unwrap();
    assert_eq!(list_sym.path_and_query(), "/v1/orders?symbol=BTC-PERP");

    let cid = ClientOrderId::new("bot:ord-1").unwrap();
    let list_cid = ListOrders::new(ListOrdersQuery::from(cid.clone()))
      .encode(&codec)
      .unwrap();
    assert_eq!(
      list_cid.path_and_query(),
      "/v1/orders?client_order_id=bot%3Aord-1"
    );

    let oid = OrderId::from_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
    let cancel_oid = CancelOrder::new(CancelOrderTarget::OrderId(oid))
      .encode(&codec)
      .unwrap();
    assert_eq!(cancel_oid.method(), HttpMethod::Delete);
    assert_eq!(cancel_oid.scope(), AuthScope::Trade);
    assert!(cancel_oid.replay_guarded());
    assert_eq!(
      cancel_oid.path_and_query(),
      "/v1/orders?order_id=550e8400-e29b-41d4-a716-446655440000"
    );

    let cancel_cid = CancelOrder::new(CancelOrderTarget::ClientOrderId(cid))
      .encode(&codec)
      .unwrap();
    assert_eq!(
      cancel_cid.path_and_query(),
      "/v1/orders?client_order_id=bot%3Aord-1"
    );

    let cancel_all = CancelOrders::all().encode(&codec).unwrap();
    assert_eq!(cancel_all.path_and_query(), "/v1/orders/batch?all=true");
    assert!(cancel_all.replay_guarded());

    let cancel_sym = CancelOrders::new(CancelOrdersTarget::from(Symbol::from("ETH-PERP")))
      .encode(&codec)
      .unwrap();
    assert_eq!(
      cancel_sym.path_and_query(),
      "/v1/orders/batch?symbol=ETH-PERP"
    );

    let start = Timestamp::from_millisecond(1_790_000_000_000).unwrap();
    let end = Timestamp::from_millisecond(1_790_000_060_000).unwrap();
    let history_q = HistoryQuery::default()
      .with_symbol("BTC-PERP")
      .with_start(start)
      .with_end(end)
      .with_limit(250)
      .with_cursor(Cursor::from("cur+1/2"));
    let history = ListOrderHistory::new(history_q.clone())
      .encode(&codec)
      .unwrap();
    assert_eq!(
      history.path_and_query(),
      "/v1/orders/history?symbol=BTC-PERP&start=1790000000000&end=1790000060000&limit=250&cursor=cur%2B1%2F2"
    );

    let get_ord = GetOrder::new(oid).encode(&codec).unwrap();
    assert_eq!(
      get_ord.path_and_query(),
      "/v1/orders/550e8400-e29b-41d4-a716-446655440000"
    );

    let fills = ListFills::new(history_q).encode(&codec).unwrap();
    assert_eq!(
      fills.path_and_query(),
      "/v1/fills?symbol=BTC-PERP&start=1790000000000&end=1790000060000&limit=250&cursor=cur%2B1%2F2"
    );

    let stats = GetMarketStats.encode(&codec).unwrap();
    assert_eq!(stats.host(), EndpointHost::LegacyStats);
    assert_eq!(stats.scope(), AuthScope::Public);
    assert!(!stats.requires_auth());
    assert_eq!(stats.path_and_query(), "/metadata/v2/stats");
  }

  #[test]
  fn query_validation_rejects_invalid_limits_ranges_and_empty_symbols() {
    let codec = DefaultJsonCodec::default();

    assert!(
      GetInstrument::new("   ")
        .encode(&codec)
        .unwrap_err()
        .is_invalid_parameter()
    );

    let bad_limit_zero = ListFills::new(HistoryQuery::default().with_limit(0))
      .encode(&codec)
      .unwrap_err();
    assert!(bad_limit_zero.is_invalid_limit());

    let bad_limit_high = ListOrderHistory::new(HistoryQuery::default().with_limit(501))
      .encode(&codec)
      .unwrap_err();
    assert!(bad_limit_high.is_invalid_limit());

    let start = Timestamp::from_millisecond(2_000).unwrap();
    let end = Timestamp::from_millisecond(1_000).unwrap();
    let bad_range = ListFills::new(HistoryQuery::default().with_start(start).with_end(end))
      .encode(&codec)
      .unwrap_err();
    assert!(bad_range.is_invalid_time_range());
  }

  #[test]
  fn decode_200_202_and_structured_variational_errors() {
    let codec = DefaultJsonCodec::default();

    let status = GetStatus
      .decode(&codec, 200, br#"{"status":"ok"}"#)
      .unwrap();
    assert!(status.status().is_ok());

    let spec = GetOpenApiSpec
      .decode(&codec, 200, br#"{"openapi":"3.1.0"}"#)
      .unwrap();
    assert_eq!(spec.as_str(), r#"{"openapi":"3.1.0"}"#);

    let placed_json = br#"{
      "placed": [{
        "order_id": "550e8400-e29b-41d4-a716-446655440000",
        "client_order_id": "bot:1",
        "parent_order_id": null,
        "symbol": "BTC-PERP",
        "side": "buy",
        "size": "0.1",
        "reduce_only": false,
        "max_slippage": "0.01",
        "created_at": 1790000000123,
        "type": "market",
        "status": "queued"
      }]
    }"#;
    let dummy_body = PlaceOrderBody::Market(PlaceMarketOrder::new(
      "BTC-PERP",
      Side::Buy,
      Decimal::from_str("0.1").unwrap(),
      Decimal::from_str("0.01").unwrap(),
    ));
    let placed = PlaceOrder::new(dummy_body)
      .decode(&codec, 202, placed_json)
      .unwrap();
    assert_eq!(placed.len(), 1);

    let err_skew = GetStatus
      .decode(
        &codec,
        401,
        br#"{"error_code":"timestamp_out_of_window","error_message":"clock skew","server_time_ms":1790000005000}"#,
      )
      .unwrap_err();
    assert!(err_skew.is_timestamp_out_of_window());
    assert_eq!(err_skew.http_status(), Some(401));
    assert_eq!(err_skew.server_time_ms(), Some(1_790_000_005_000));

    let err_unknown = GetStatus
      .decode(
        &codec,
        504,
        br#"{"error_code":"outcome_unknown","error_message":"timed out"}"#,
      )
      .unwrap_err();
    assert!(err_unknown.is_outcome_unknown());
    assert_eq!(err_unknown.error_code(), Some(&ErrorCode::OutcomeUnknown));

    let err_replay = GetStatus
      .decode(
        &codec,
        409,
        br#"{"error_code":"replayed_request","error_message":"duplicate signature"}"#,
      )
      .unwrap_err();
    assert!(err_replay.is_replayed_request());

    let err_ip = GetStatus
      .decode(
        &codec,
        403,
        br#"{"error_code":"ip_not_allowed","error_message":"beta IP allowlist"}"#,
      )
      .unwrap_err();
    assert!(err_ip.is_ip_not_allowed());

    let err_rate = GetStatus
      .decode(
        &codec,
        429,
        br#"{"error_code":"rate_limited","error_message":"slow down","retry_after_ms":2500}"#,
      )
      .unwrap_err();
    assert!(err_rate.is_rate_limited());
    assert_eq!(err_rate.retry_after_ms(), Some(2500));

    let err_html = GetStatus
      .decode(&codec, 502, b"<html>Bad Gateway</html>")
      .unwrap_err();
    assert!(matches!(err_html, DecodeError::HttpStatus(_)));
    assert_eq!(err_html.http_status(), Some(502));
  }
}

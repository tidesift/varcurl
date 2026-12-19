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

#[test]
fn network_enums_clock_and_core_errors_full_coverage() {
  use crate::{
    BodyTooLargeError, EncodeError, EndpointConfigError, EndpointUrlError, EndpointUrlField,
    InvalidHexCredentialError, InvalidLimitError, InvalidTimeRangeError, SigningError,
  };

  assert_eq!(Environment::default(), Environment::Mainnet);
  assert!(Environment::Mainnet.is_mainnet());
  assert!(!Environment::Mainnet.is_testnet());
  assert!(Environment::Testnet.is_testnet());
  assert!(!Environment::Testnet.is_mainnet());
  assert_eq!(std::format!("{}", Environment::Mainnet), "mainnet");
  assert_eq!(std::format!("{}", Environment::Testnet), "testnet");
  assert_eq!(
    Environment::Testnet.legacy_stats_url(),
    LEGACY_STATS_BASE_URL
  );

  assert!(AuthScope::Public.is_public());
  assert!(!AuthScope::Public.is_read());
  assert!(!AuthScope::Public.is_trade());
  assert_eq!(AuthScope::Public.as_str(), "public");
  assert_eq!(std::format!("{}", AuthScope::Public), "public");

  assert!(AuthScope::Read.is_read());
  assert!(!AuthScope::Read.is_public());
  assert!(!AuthScope::Read.is_trade());
  assert_eq!(AuthScope::Read.as_str(), "read");
  assert_eq!(std::format!("{}", AuthScope::Read), "read");

  assert!(AuthScope::Trade.is_trade());
  assert!(!AuthScope::Trade.is_public());
  assert!(!AuthScope::Trade.is_read());
  assert_eq!(AuthScope::Trade.as_str(), "trade");
  assert_eq!(std::format!("{}", AuthScope::Trade), "trade");

  assert_eq!(ClockOffsetTracker::default(), ClockOffsetTracker::new());
  assert_eq!(
    ClockOffsetTracker::recommended_fill_poll_start_ms(i64::MIN),
    i64::MIN
  );

  let cfg = RateLimitConfig::new(120, 30_000);
  assert_eq!(cfg.max_weight(), 120);
  assert_eq!(cfg.window_ms(), 30_000);

  let btl = BodyTooLargeError::new(70_000, MAX_ORDER_BODY_BYTES);
  assert_eq!(btl.actual_bytes(), 70_000);
  assert_eq!(btl.max_bytes(), MAX_ORDER_BODY_BYTES);
  assert!(std::format!("{btl}").contains("70000"));
  let enc_btl = EncodeError::BodyTooLarge(btl);
  assert!(enc_btl.is_body_too_large());
  assert!(!enc_btl.is_invalid_limit());
  assert!(!enc_btl.is_invalid_time_range());
  assert!(std::format!("{enc_btl}").contains("70000"));

  let lim = InvalidLimitError::new(501, 1, 500);
  assert_eq!(lim.limit(), 501);
  assert_eq!(lim.min(), 1);
  assert_eq!(lim.max(), 500);
  assert!(std::format!("{lim}").contains("501"));
  let enc_lim = EncodeError::InvalidLimit(lim);
  assert!(enc_lim.is_invalid_limit());
  assert!(std::format!("{enc_lim}").contains("501"));

  let tr = InvalidTimeRangeError::new(2_000, 1_000);
  assert_eq!(tr.start_ms(), 2_000);
  assert_eq!(tr.end_ms(), 1_000);
  assert!(std::format!("{tr}").contains("2000"));
  let enc_tr = EncodeError::InvalidTimeRange(tr);
  assert!(enc_tr.is_invalid_time_range());
  assert!(std::format!("{enc_tr}").contains("2000"));

  assert!(InvalidHexCredentialError::MissingPrefix.is_missing_prefix());
  assert!(!InvalidHexCredentialError::MissingPrefix.is_invalid_length());
  assert!(InvalidHexCredentialError::InvalidLength.is_invalid_length());
  assert!(InvalidHexCredentialError::InvalidHexChar.is_invalid_hex_char());
  assert!(InvalidHexCredentialError::UppercaseNotAllowed.is_uppercase_not_allowed());
  for err in [
    InvalidHexCredentialError::MissingPrefix,
    InvalidHexCredentialError::InvalidLength,
    InvalidHexCredentialError::InvalidHexChar,
    InvalidHexCredentialError::UppercaseNotAllowed,
  ] {
    assert!(!std::format!("{err}").is_empty());
  }

  let sign_cred = SigningError::from(InvalidHexCredentialError::InvalidHexChar);
  assert!(sign_cred.is_invalid_credential());
  assert!(!sign_cred.is_negative_timestamp());
  assert!(!std::format!("{sign_cred}").is_empty());

  let sign_neg = SigningError::NegativeTimestamp;
  assert!(sign_neg.is_negative_timestamp());
  assert!(!sign_neg.is_invalid_credential());
  assert!(!std::format!("{sign_neg}").is_empty());

  assert!(EndpointUrlField::RestBase.is_rest_base());
  assert!(!EndpointUrlField::RestBase.is_legacy_stats_base());
  assert!(EndpointUrlField::LegacyStatsBase.is_legacy_stats_base());
  assert!(!EndpointUrlField::LegacyStatsBase.is_rest_base());
  assert_eq!(
    std::format!("{}", EndpointUrlField::RestBase),
    "rest_base_url"
  );
  assert_eq!(
    std::format!("{}", EndpointUrlField::LegacyStatsBase),
    "legacy_stats_base_url"
  );

  let ep_err = EndpointConfigError::new(
    EndpointUrlField::RestBase,
    EndpointUrlError::UnsupportedScheme,
  );
  assert_eq!(ep_err.field(), EndpointUrlField::RestBase);
  assert_eq!(ep_err.reason(), EndpointUrlError::UnsupportedScheme);
  assert!(std::format!("{ep_err}").contains("rest_base_url"));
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

  #[test]
  fn auth_signing_context_encoded_request_and_alloc_errors_full_coverage() {
    use core::str::FromStr as _;

    use varcurl_types::{
      ClientOrderId, Decimal, OrderId, Side, Symbol, Utf8Bytes,
      order::{
        CancelOrderTarget, CancelOrdersTarget, HistoryQuery, ListOrdersQuery, PlaceMarketOrder,
        PlaceOrderBody,
      },
    };

    use crate::{
      DecodeError, EncodeError, EndpointUrlField, HttpStatusError,
      http::{
        CancelOrder, CancelOrders, GetInstrument, GetOrder, GetPosition, GetTicker, ListFills,
        ListOrderHistory, ListOrders, PlaceOrder,
      },
    };

    // PublicKeyHex, SignatureHex, BodySha256Hex parse errors + Display + AsRef.
    let bad_pk = format!("0x{}", "g".repeat(64));
    assert_eq!(
      PublicKeyHex::parse(&bad_pk),
      Err(InvalidHexCredentialError::InvalidHexChar)
    );
    let key = PublicKeyHex::parse(VECTOR_PUBKEY).unwrap();
    assert_eq!(format!("{key}"), VECTOR_PUBKEY);
    assert_eq!(key.as_ref(), VECTOR_PUBKEY);

    assert_eq!(
      SignatureHex::parse("abcd"),
      Err(InvalidHexCredentialError::MissingPrefix)
    );
    assert_eq!(
      SignatureHex::parse("0x1234"),
      Err(InvalidHexCredentialError::InvalidLength)
    );
    let bad_sig = format!("0x{}", "z".repeat(128));
    assert_eq!(
      SignatureHex::parse(&bad_sig),
      Err(InvalidHexCredentialError::InvalidHexChar)
    );
    let sig = SignatureHex::parse(VECTOR_SIG_TESTNET).unwrap();
    assert_eq!(format!("{sig}"), VECTOR_SIG_TESTNET);
    assert_eq!(sig.as_ref(), VECTOR_SIG_TESTNET);

    let parsed_empty = BodySha256Hex::parse(EMPTY_BODY_SHA256_HEX).unwrap();
    assert_eq!(parsed_empty, BodySha256Hex::empty());
    assert_eq!(format!("{parsed_empty}"), EMPTY_BODY_SHA256_HEX);
    assert_eq!(parsed_empty.as_ref(), EMPTY_BODY_SHA256_HEX);
    assert_eq!(
      BodySha256Hex::parse("short"),
      Err(InvalidHexCredentialError::InvalidLength)
    );
    assert_eq!(
      BodySha256Hex::parse(&EMPTY_BODY_SHA256_HEX.to_ascii_uppercase()),
      Err(InvalidHexCredentialError::UppercaseNotAllowed)
    );
    assert_eq!(
      BodySha256Hex::parse(&"z".repeat(64)),
      Err(InvalidHexCredentialError::InvalidHexChar)
    );

    // SignedHeaders getters.
    let signed = SignedHeaders::new(key.clone(), 1_790_000_000_123, sig.clone()).unwrap();
    assert_eq!(signed.public_key(), &key);
    assert_eq!(signed.timestamp_ms(), 1_790_000_000_123);
    assert_eq!(signed.signature(), &sig);

    // SignRequestContext getters + canonical_signing_message.
    let ctx = SignRequestContext::new(
      Environment::Mainnet,
      HttpMethod::Post,
      "/v1/orders",
      b"{}",
      1_790_000_000_123,
      AuthScope::Trade,
      true,
    );
    assert_eq!(ctx.environment(), Environment::Mainnet);
    assert_eq!(ctx.method(), HttpMethod::Post);
    assert_eq!(ctx.path_and_query(), "/v1/orders");
    assert_eq!(ctx.body(), b"{}");
    assert_eq!(ctx.timestamp_ms(), 1_790_000_000_123);
    assert_eq!(ctx.scope(), AuthScope::Trade);
    assert!(ctx.replay_guarded());
    let ctx_msg = ctx.canonical_signing_message(&key, &parsed_empty);
    assert_eq!(
      ctx_msg,
      build_canonical_signing_message(
        Environment::Mainnet,
        &key,
        1_790_000_000_123,
        HttpMethod::Post,
        "/v1/orders",
        &parsed_empty,
      )
    );

    // EndpointHost predicates + Default.
    assert_eq!(EndpointHost::default(), EndpointHost::OmniApi);
    assert!(EndpointHost::OmniApi.is_omni_api());
    assert!(!EndpointHost::OmniApi.is_legacy_stats());
    assert!(EndpointHost::LegacyStats.is_legacy_stats());
    assert!(!EndpointHost::LegacyStats.is_omni_api());

    // EncodedRequest methods: weight, signed_headers, with_signed_headers, set_signed_headers,
    // canonical_signing_message, headers with JSON body, sign_with on public / negative / failing.
    struct FailingSigner {
      key: PublicKeyHex,
    }
    impl RequestSigner for FailingSigner {
      fn public_key(&self) -> &PublicKeyHex {
        &self.key
      }
      fn sign_request(&self, _ctx: &SignRequestContext<'_>) -> Result<SignedHeaders, SigningError> {
        Err(SigningError::Backend(Utf8Bytes::from_static("kms offline")))
      }
    }
    let failing = FailingSigner { key: key.clone() };
    assert_eq!(failing.public_key(), &key);

    let signer = StaticTestSigner {
      key: key.clone(),
      sig,
    };
    assert_eq!(signer.public_key(), &key);

    let req = EncodedRequest::new(
      EndpointHost::OmniApi,
      HttpMethod::Post,
      "/v1/orders",
      EncodedBody::Json(std::vec![b'{', b'}']),
      AuthScope::Trade,
      true,
      2,
    );
    assert_eq!(req.weight(), 2);
    assert!(req.signed_headers().is_none());
    assert_eq!(req.headers().len(), 1);
    assert_eq!(
      req.canonical_signing_message(Environment::Mainnet, &key, 1_790_000_000_123, &parsed_empty),
      ctx_msg
    );
    let mut with_hdrs = req.with_signed_headers(signed.clone());
    assert_eq!(with_hdrs.signed_headers(), Some(&signed));
    assert_eq!(with_hdrs.headers().len(), 4);
    with_hdrs.set_signed_headers(signed.clone());
    assert_eq!(with_hdrs.signed_headers(), Some(&signed));

    assert_eq!(
      with_hdrs.sign_with(Environment::Mainnet, -1, &signer),
      Err(SigningError::NegativeTimestamp)
    );
    let backend_err = with_hdrs
      .sign_with(Environment::Mainnet, 1_790_000_000_123, &failing)
      .unwrap_err();
    assert!(backend_err.is_backend());
    assert!(format!("{backend_err}").contains("kms offline"));

    let mut public_req = EncodedRequest::new(
      EndpointHost::LegacyStats,
      HttpMethod::Get,
      "/metadata/v2/stats",
      EncodedBody::Empty,
      AuthScope::Public,
      false,
      1,
    );
    assert!(public_req.headers().is_empty());
    public_req
      .sign_with(Environment::Mainnet, -1, &failing)
      .unwrap();
    assert!(public_req.signed_headers().is_none());

    // EndpointOptions::with_environment and Endpoints::base_url_for(LegacyStats).
    let opts = EndpointOptions::default().with_environment(Environment::Testnet);
    assert_eq!(opts.environment(), Environment::Testnet);
    assert!(opts.rest_base_url().is_none());
    assert!(opts.legacy_stats_base_url().is_none());
    let resolved = opts.resolve().unwrap();
    assert_eq!(resolved, Endpoints::testnet());
    assert_eq!(
      resolved.base_url_for(EndpointHost::LegacyStats),
      crate::LEGACY_STATS_BASE_URL
    );
    let bad_legacy = EndpointOptions::default()
      .with_legacy_stats_base_url("ftp://bad.stats")
      .resolve()
      .unwrap_err();
    assert_eq!(bad_legacy.field(), EndpointUrlField::LegacyStatsBase);

    // RateLimitHeaders malformed/empty/missing branches + RateLimitBudget sync with empty headers.
    let empty_hdrs = RateLimitHeaders::parse([
      ("x-ratelimit-limit", "bad"),
      ("x-ratelimit-remaining", "bad"),
      ("x-ratelimit-reset", "bad"),
      ("retry-after", "not-a-delay"),
      ("x-request-id", "   "),
      ("x-other", "ignored"),
    ]);
    assert_eq!(empty_hdrs.limit(), None);
    assert_eq!(empty_hdrs.remaining(), None);
    assert_eq!(empty_hdrs.reset_epoch_secs(), None);
    assert_eq!(empty_hdrs.retry_after_secs(), None);
    assert_eq!(empty_hdrs.retry_after(), None);
    assert!(empty_hdrs.request_id().is_none());

    let mut budget = RateLimitBudget::default();
    budget.sync_from_headers(1_000, &empty_hdrs);
    assert_eq!(budget.remaining(1_000), 60);
    let partial = RateLimitHeaders::parse([("x-ratelimit-remaining", "25")]);
    assert_eq!(partial.retry_after(), None);
    budget.sync_from_headers(2_000, &partial);
    assert_eq!(budget.remaining(2_000), 25);

    // Alloc EncodeError / DecodeError variants & helpers.
    let enc_param = EncodeError::InvalidParameter(Utf8Bytes::from_static("empty symbol"));
    assert!(enc_param.is_invalid_parameter());
    assert!(format!("{enc_param}").contains("empty symbol"));

    let http_429 = DecodeError::HttpStatus(HttpStatusError::from_bytes(429, b"slow down"));
    assert!(http_429.is_http_status());
    assert!(!http_429.is_api());
    assert!(!http_429.is_invalid_utf8());
    assert!(http_429.api_error().is_none());
    assert!(http_429.error_code().is_none());
    assert_eq!(http_429.http_status(), Some(429));
    assert!(http_429.is_rate_limited());
    assert!(!http_429.is_outcome_unknown());
    assert!(!http_429.is_timestamp_out_of_window());
    assert!(!http_429.is_replayed_request());
    assert!(!http_429.is_ip_not_allowed());
    assert_eq!(http_429.server_time_ms(), None);
    assert_eq!(http_429.retry_after_ms(), None);
    assert!(!format!("{http_429}").is_empty());

    let bad_utf8 = DecodeError::InvalidUtf8(Utf8Bytes::from_static("not utf8"));
    assert!(bad_utf8.is_invalid_utf8());
    assert_eq!(bad_utf8.http_status(), None);
    assert!(!bad_utf8.is_rate_limited());
    assert!(format!("{bad_utf8}").contains("not utf8"));

    // Operation struct constructors and getters.
    let inst_op = GetInstrument::new("BTC-PERP");
    assert_eq!(inst_op.symbol(), "BTC-PERP");
    let tick_op = GetTicker::new("ETH-PERP");
    assert_eq!(tick_op.symbol(), "ETH-PERP");
    let pos_op = GetPosition::new("SOL-PERP");
    assert_eq!(pos_op.symbol(), "SOL-PERP");
    let body = PlaceOrderBody::Market(PlaceMarketOrder::new(
      "BTC-PERP",
      Side::Buy,
      Decimal::from_str("0.5").unwrap(),
      Decimal::from_str("0.01").unwrap(),
    ));
    let place_op = PlaceOrder::new(body.clone());
    assert_eq!(place_op.body(), &body);
    let list_op = ListOrders::default();
    assert_eq!(list_op.query(), &ListOrdersQuery::All);
    let cid = ClientOrderId::new("bot:get-1").unwrap();
    let cancel_op = CancelOrder::new(CancelOrderTarget::ClientOrderId(cid));
    assert!(cancel_op.target().is_client_order_id());
    let cancel_batch_op = CancelOrders::new(CancelOrdersTarget::from(Symbol::from("BTC-PERP")));
    assert!(cancel_batch_op.target().is_symbol());
    let hist_op = ListOrderHistory::default();
    assert_eq!(hist_op.query(), &HistoryQuery::default());
    let fills_op = ListFills::default();
    assert_eq!(fills_op.query(), &HistoryQuery::default());
    let oid = OrderId::from_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
    let get_ord_op = GetOrder::new(oid);
    assert_eq!(get_ord_op.order_id(), oid);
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
    AuthScope, DecodeError, DefaultJsonCodec, EndpointHost, HttpMethod, HttpOperation as _,
    JsonError, MAX_ORDER_BODY_BYTES,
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

  struct FailingEncodeCodec;

  impl JsonCodec for FailingEncodeCodec {
    fn encode_vec<T: serde::Serialize + ?Sized>(
      &self,
      _value: &T,
    ) -> Result<std::vec::Vec<u8>, JsonError> {
      Err(
        DefaultJsonCodec::default()
          .decode_slice::<u8>(b"not-json")
          .unwrap_err(),
      )
    }

    fn decode_slice<T: serde::de::DeserializeOwned>(&self, bytes: &[u8]) -> Result<T, JsonError> {
      DefaultJsonCodec::default().decode_slice(bytes)
    }
  }

  #[test]
  fn encode_errors_and_decode_all_17_operations_plus_edge_cases() {
    use std::format;

    let codec = DefaultJsonCodec::default();

    // Symbol and cursor validation error paths across every parameterized operation.
    assert!(
      GetTicker::new(" ")
        .encode(&codec)
        .unwrap_err()
        .is_invalid_parameter()
    );
    assert!(
      GetPosition::new("")
        .encode(&codec)
        .unwrap_err()
        .is_invalid_parameter()
    );
    assert!(
      ListOrders::new(ListOrdersQuery::from(Symbol::from("  ")))
        .encode(&codec)
        .unwrap_err()
        .is_invalid_parameter()
    );
    assert!(
      CancelOrders::new(CancelOrdersTarget::from(Symbol::from("")))
        .encode(&codec)
        .unwrap_err()
        .is_invalid_parameter()
    );
    assert!(
      ListOrderHistory::new(HistoryQuery::default().with_symbol(" "))
        .encode(&codec)
        .unwrap_err()
        .is_invalid_parameter()
    );
    assert!(
      ListFills::new(HistoryQuery::default().with_cursor(Cursor::from("")))
        .encode(&codec)
        .unwrap_err()
        .is_invalid_parameter()
    );

    // Empty HistoryQuery encodes bare paths without `?`.
    assert_eq!(
      ListOrderHistory::default()
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/orders/history"
    );
    assert_eq!(
      ListFills::default()
        .encode(&codec)
        .unwrap()
        .path_and_query(),
      "/v1/fills"
    );

    // Json encode error path on PlaceOrder.
    let place_body = PlaceOrderBody::Market(PlaceMarketOrder::new(
      "BTC-PERP",
      Side::Buy,
      Decimal::from_str("0.1").unwrap(),
      Decimal::from_str("0.01").unwrap(),
    ));
    let enc_json_err = PlaceOrder::new(place_body)
      .encode(&FailingEncodeCodec)
      .unwrap_err();
    assert!(enc_json_err.is_json());
    assert!(!format!("{enc_json_err}").is_empty());

    // Decode all remaining 14 operations cleanly inside varcurl-proto.
    let instrument_json = r#"{
      "symbol":"BTC-PERP",
      "underlying":"BTC",
      "settlement_asset":"USDC",
      "contract_multiplier":1,
      "price_precision":{"min_decimal_figures":2,"max_decimal_only_figures":4,"max_significant_figures":6},
      "min_notional":"10",
      "close_only":false,
      "margin_modes":["cross","isolated"],
      "status":"open",
      "size_step":"0.001",
      "next_open_at":null,
      "next_close_at":null,
      "scheduled_delist_at":null
    }"#;
    let ticker_json = r#"{"symbol":"BTC-PERP","mark_price":"95000.25","index_price":"95001.00","updated_at":1796621764986}"#;
    let account_json = r#"{
      "equity":"12500.50",
      "unrealized_pnl":"-150.25",
      "initial_margin":"2000.00",
      "maintenance_margin":"1000.00",
      "cross":{"balance":"10000.50","initial_margin":"1500.00","maintenance_margin":"750.00","available":"8500.50"},
      "isolated":[]
    }"#;
    let position_json = r#"{
      "symbol":"BTC-PERP",
      "size":"0.5",
      "entry_price":"94000.0",
      "mark_price":"95000.0",
      "unrealized_pnl":"500.0",
      "realized_pnl":"12.5",
      "cum_funding":"-3.25",
      "initial_margin":"950.0",
      "maintenance_margin":"475.0",
      "liquidation_price":"80000.0",
      "margin_mode":"cross",
      "leverage":"50",
      "isolated_margin":null,
      "opened_at":1796600000000,
      "updated_at":1796620000000
    }"#;
    let order_json = r#"{
      "order_id":"550e8400-e29b-41d4-a716-446655440000",
      "client_order_id":"bot:1",
      "parent_order_id":null,
      "symbol":"BTC-PERP",
      "side":"buy",
      "size":"0.1",
      "reduce_only":false,
      "max_slippage":"0.01",
      "created_at":1790000000123,
      "type":"market",
      "status":"queued"
    }"#;
    let fills_json = r#"{
      "results":[{
        "trade_id":"660e8400-e29b-41d4-a716-446655440000",
        "order_id":"550e8400-e29b-41d4-a716-446655440000",
        "client_order_id":"bot:1",
        "symbol":"BTC-PERP",
        "type":"trade",
        "side":"buy",
        "size":"0.1",
        "price":"95000.00",
        "created_at":1790000000200
      }]
    }"#;
    let stats_json = r#"{
      "total_volume_24h":"100",
      "cumulative_volume":"1000",
      "tvl":"500",
      "open_interest":"250",
      "num_markets":1,
      "loss_refund":{"pool_size":"0","refunded_24h":"0"},
      "listings":[]
    }"#;

    let instruments_page = format!(r#"{{"results":[{instrument_json}]}}"#);
    let tickers_page = format!(r#"{{"results":[{ticker_json}]}}"#);
    let positions_page = format!(r#"{{"results":[{position_json}]}}"#);
    let orders_page = format!(r#"{{"results":[{order_json}]}}"#);
    let canceled_json = format!(r#"{{"canceled":[{order_json}]}}"#);

    assert_eq!(
      ListInstruments
        .decode(&codec, 200, instruments_page.as_bytes())
        .unwrap()
        .len(),
      1
    );
    assert_eq!(
      GetInstrument::new("BTC-PERP")
        .decode(&codec, 200, instrument_json.as_bytes())
        .unwrap()
        .symbol(),
      "BTC-PERP"
    );
    assert_eq!(
      ListTickers
        .decode(&codec, 200, tickers_page.as_bytes())
        .unwrap()
        .len(),
      1
    );
    assert_eq!(
      GetTicker::new("BTC-PERP")
        .decode(&codec, 200, ticker_json.as_bytes())
        .unwrap()
        .symbol(),
      "BTC-PERP"
    );
    assert_eq!(
      GetAccount
        .decode(&codec, 200, account_json.as_bytes())
        .unwrap()
        .equity(),
      Decimal::from_str("12500.50").unwrap()
    );
    assert_eq!(
      ListPositions
        .decode(&codec, 200, positions_page.as_bytes())
        .unwrap()
        .len(),
      1
    );
    assert!(
      GetPosition::new("BTC-PERP")
        .decode(&codec, 200, position_json.as_bytes())
        .unwrap()
        .is_long()
    );
    assert_eq!(
      ListOrders::all()
        .decode(&codec, 200, orders_page.as_bytes())
        .unwrap()
        .len(),
      1
    );
    let oid = OrderId::from_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
    assert_eq!(
      CancelOrder::new(CancelOrderTarget::OrderId(oid))
        .decode(&codec, 200, order_json.as_bytes())
        .unwrap()
        .order_id(),
      oid
    );
    assert_eq!(
      CancelOrders::all()
        .decode(&codec, 200, canceled_json.as_bytes())
        .unwrap()
        .len(),
      1
    );
    assert_eq!(
      ListOrderHistory::default()
        .decode(&codec, 200, orders_page.as_bytes())
        .unwrap()
        .len(),
      1
    );
    assert_eq!(
      GetOrder::new(oid)
        .decode(&codec, 200, order_json.as_bytes())
        .unwrap()
        .order_id(),
      oid
    );
    assert_eq!(
      ListFills::default()
        .decode(&codec, 200, fills_json.as_bytes())
        .unwrap()
        .len(),
      1
    );
    assert_eq!(
      GetMarketStats
        .decode(&codec, 200, stats_json.as_bytes())
        .unwrap()
        .num_markets(),
      1
    );

    // GetOpenApiSpec decode error paths: invalid UTF-8, structured non-2xx, and HTML non-2xx.
    assert!(
      GetOpenApiSpec
        .decode(&codec, 200, &[0xFF, 0xFE])
        .unwrap_err()
        .is_invalid_utf8()
    );
    let spec_api_err = GetOpenApiSpec
      .decode(
        &codec,
        401,
        b"  {\"error_code\":\"unknown_key\",\"error_message\":\"bad key\"}",
      )
      .unwrap_err();
    assert!(spec_api_err.is_api());
    match spec_api_err {
      DecodeError::Api(resp) => {
        assert_eq!(resp.status(), 401);
        assert_eq!(resp.error_body().error_code(), &ErrorCode::UnknownKey);
        assert!(format!("{resp}").contains("unknown_key"));
        let owned = resp.into_body();
        assert_eq!(owned.error_code(), &ErrorCode::UnknownKey);
      }
      other => panic!("expected DecodeError::Api, got {other:?}"),
    }
    assert!(
      GetOpenApiSpec
        .decode(&codec, 502, b"<html>502</html>")
        .unwrap_err()
        .is_http_status()
    );

    // Non-2xx malformed JSON object, empty body, and 200 invalid JSON.
    assert!(
      GetStatus
        .decode(&codec, 400, br#"{"unexpected":true}"#)
        .unwrap_err()
        .is_http_status()
    );
    assert!(
      GetStatus
        .decode(&codec, 503, b"")
        .unwrap_err()
        .is_http_status()
    );
    let json_err = GetStatus.decode(&codec, 200, b"{not json}").unwrap_err();
    assert!(json_err.is_json());
    assert_eq!(json_err.http_status(), None);
    assert!(!format!("{json_err}").is_empty());
  }
}

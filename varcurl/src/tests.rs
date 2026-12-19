use super::VERSION;

#[test]
fn version_is_non_empty() {
  assert!(!VERSION.is_empty());
}

#[cfg(all(feature = "std", feature = "transport"))]
mod transport_core_tests {
  use core::{
    fmt,
    future::Future,
    pin::Pin,
    task::{Context, Poll, Waker},
    time::Duration,
  };
  use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
  };

  use tidecurl_transport::{
    AsyncHttpTransport, BoxHttpFuture, RawHttpRequest, RawHttpResponse, SyncHttpTransport,
    http_types::{HeaderMap, HeaderName, HeaderValue, StatusCode, Version, header::CONTENT_TYPE},
  };
  use varcurl_proto::{
    AuthScope, EncodedBody, EncodedRequest, EndpointHost, EndpointOptions, Endpoints, Environment,
    HttpMethod, PublicKeyHex, RateLimitBudget, RequestSigner, SignRequestContext, SignatureHex,
    SignedHeaders, SigningError, X_REQUEST_TIMESTAMP_MS_HEADER, X_VARIATIONAL_KEY_HEADER,
    X_VARIATIONAL_SIGNATURE_HEADER,
  };

  use crate::http::{AsyncHttpClient, SyncHttpClient, build_raw_request, parse_rate_limit_headers};

  const TEST_PUBKEY: &str = "0x17cb79fb2b4120f2b1ec65e4198d6e08b28e813feb01e4a400839b85e18080ce";
  const TEST_SIG: &str = "0x220cd5edab6547e74fb79110fe4c2fcd9a6cbd014ce96874d5c527d3d2a51010d3712df3af73ec76d7223b8a8c16567613b6f658d3db2dfeed75d79d2d5f790f";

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
        .unwrap_or(Err(MockErr("no mock HTTP response queued")))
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

  struct StaticSigner {
    key: PublicKeyHex,
    sig: SignatureHex,
  }

  impl StaticSigner {
    fn new() -> Self {
      Self {
        key: PublicKeyHex::parse(TEST_PUBKEY).unwrap(),
        sig: SignatureHex::parse(TEST_SIG).unwrap(),
      }
    }
  }

  impl RequestSigner for StaticSigner {
    fn public_key(&self) -> &PublicKeyHex {
      &self.key
    }

    fn sign_request(&self, ctx: &SignRequestContext<'_>) -> Result<SignedHeaders, SigningError> {
      SignedHeaders::new(self.key.clone(), ctx.timestamp_ms(), self.sig.clone())
    }
  }

  fn raw_response(status: u16, headers: HeaderMap, body: &[u8]) -> RawHttpResponse {
    RawHttpResponse::new(
      StatusCode::from_u16(status).unwrap(),
      Version::HTTP_11,
      headers,
      body.to_vec(),
    )
  }

  #[test]
  fn build_raw_request_resolves_hosts_and_redacts_signature() {
    let endpoints = EndpointOptions::official(Environment::Testnet)
      .with_rest_base_url("https://omni.example/")
      .with_legacy_stats_base_url("https://stats.example/")
      .resolve()
      .unwrap();

    // Unauthenticated legacy stats request.
    let stats_req = EncodedRequest::new(
      EndpointHost::LegacyStats,
      HttpMethod::Get,
      "/metadata/v2/stats",
      EncodedBody::Empty,
      AuthScope::Public,
      false,
      1,
    );
    let raw_stats = build_raw_request(&endpoints, stats_req).unwrap();
    assert_eq!(raw_stats.method(), HttpMethod::Get);
    assert_eq!(raw_stats.url(), "https://stats.example/metadata/v2/stats");
    assert!(raw_stats.headers().is_empty());
    assert!(raw_stats.body().is_none());

    // Signed POST request with JSON body.
    let signer = StaticSigner::new();
    let mut post_req = EncodedRequest::new(
      EndpointHost::OmniApi,
      HttpMethod::Post,
      "/v1/orders",
      EncodedBody::Json(br#"{"type":"market"}"#.to_vec()),
      AuthScope::Trade,
      true,
      1,
    );
    post_req
      .sign_with(Environment::Testnet, 1_790_000_000_123, &signer)
      .unwrap();
    let raw_post = build_raw_request(&endpoints, post_req).unwrap();
    assert_eq!(raw_post.method(), HttpMethod::Post);
    assert_eq!(raw_post.url(), "https://omni.example/v1/orders");
    assert_eq!(raw_post.body_bytes(), br#"{"type":"market"}"#);
    assert_eq!(
      raw_post
        .headers()
        .get(CONTENT_TYPE)
        .unwrap()
        .to_str()
        .unwrap(),
      "application/json"
    );
    assert_eq!(
      raw_post
        .headers()
        .get(X_VARIATIONAL_KEY_HEADER)
        .unwrap()
        .to_str()
        .unwrap(),
      TEST_PUBKEY
    );
    assert_eq!(
      raw_post
        .headers()
        .get(X_REQUEST_TIMESTAMP_MS_HEADER)
        .unwrap()
        .to_str()
        .unwrap(),
      "1790000000123"
    );
    let sig_hdr = raw_post
      .headers()
      .get(X_VARIATIONAL_SIGNATURE_HEADER)
      .unwrap();
    assert_eq!(sig_hdr.to_str().unwrap(), TEST_SIG);
    assert!(sig_hdr.is_sensitive());
    assert!(!format!("{raw_post:?}").contains(TEST_SIG));
  }

  #[test]
  fn parse_rate_limit_headers_extracts_metadata_and_syncs_budget() {
    let mut headers = HeaderMap::new();
    headers.insert(
      HeaderName::from_static("x-ratelimit-limit"),
      HeaderValue::from_static("60"),
    );
    headers.insert(
      HeaderName::from_static("x-ratelimit-remaining"),
      HeaderValue::from_static("12"),
    );
    headers.insert(
      HeaderName::from_static("x-ratelimit-reset"),
      HeaderValue::from_static("1790000060"),
    );
    headers.insert(
      HeaderName::from_static("retry-after"),
      HeaderValue::from_static("3"),
    );
    headers.insert(
      HeaderName::from_static("x-request-id"),
      HeaderValue::from_static("req-xyz-789"),
    );
    headers.insert(
      HeaderName::from_static("x-non-utf8"),
      HeaderValue::from_bytes(&[0xFF, 0xFE]).unwrap(),
    );

    let resp = raw_response(429, headers, b"{}");
    let parsed = parse_rate_limit_headers(&resp);
    assert_eq!(parsed.limit(), Some(60));
    assert_eq!(parsed.remaining(), Some(12));
    assert_eq!(parsed.reset_epoch_secs(), Some(1_790_000_060));
    assert_eq!(parsed.retry_after(), Some(Duration::from_secs(3)));
    assert_eq!(parsed.request_id().unwrap().as_str(), "req-xyz-789");

    let mut budget = RateLimitBudget::default();
    budget.sync_from_headers(1_790_000_000_000, &parsed);
    assert_eq!(budget.remaining(1_790_000_000_000), 0);
    assert_eq!(
      budget.retry_after(1_790_000_000_000, 1),
      Some(Duration::from_secs(3))
    );
    assert_eq!(budget.remaining(1_790_000_003_000), 12);
  }

  #[test]
  fn sync_and_async_clients_builders_accessors_debug_and_send_encoded() {
    let bad_ep =
      EndpointOptions::official(Environment::Mainnet).with_rest_base_url("ftp://bad.example");
    assert!(SyncHttpClient::from_endpoint_options(&bad_ep, MockHttp::new(vec![])).is_err());
    assert!(AsyncHttpClient::from_endpoint_options(&bad_ep, MockHttp::new(vec![])).is_err());

    let shared_signer: Arc<dyn RequestSigner + Send + Sync> = Arc::new(StaticSigner::new());
    let mut sync_client = SyncHttpClient::official(
      Environment::Mainnet,
      MockHttp::new(vec![
        Ok(raw_response(200, HeaderMap::new(), b"ok")),
        Err(MockErr("sync io error")),
      ]),
    )
    .with_signer(StaticSigner::new())
    .with_clock_offset_ms(250);
    assert_eq!(sync_client.endpoints(), &Endpoints::mainnet());
    assert_eq!(
      sync_client.signer_public_key().unwrap().as_str(),
      TEST_PUBKEY
    );
    assert_eq!(sync_client.clock().offset_ms(), 250);
    sync_client.clock_mut().reset();
    assert_eq!(sync_client.clock().offset_ms(), 0);
    let sync_dbg = format!("{sync_client:?}");
    assert!(sync_dbg.contains("SyncHttpClient"));
    assert!(sync_dbg.contains(TEST_PUBKEY));
    assert!(!sync_dbg.contains(TEST_SIG));

    let sync_client = sync_client
      .without_signer()
      .with_shared_signer(Arc::clone(&shared_signer));
    assert!(sync_client.signer_public_key().is_some());
    let mut sync_client = sync_client.without_signer();
    assert!(sync_client.signer_public_key().is_none());

    let req = EncodedRequest::new(
      EndpointHost::LegacyStats,
      HttpMethod::Get,
      "/metadata/v2/stats",
      EncodedBody::Empty,
      AuthScope::Public,
      false,
      1,
    );
    let resp = sync_client.send_encoded(req.clone()).unwrap();
    assert_eq!(resp.status_code(), 200);
    assert_eq!(resp.body(), b"ok");
    let err = sync_client.send_encoded(req.clone()).unwrap_err();
    assert!(err.is_transport());
    assert!(err.to_string().contains("sync io error"));
    assert_eq!(sync_client.transport().requests.lock().unwrap().len(), 2);
    let _ = sync_client.transport_mut();
    assert_eq!(sync_client.into_transport().take_requests().len(), 2);

    // Async mirror.
    let custom_ep =
      EndpointOptions::official(Environment::Testnet).with_rest_base_url("https://testnet.example");
    let mut async_client = AsyncHttpClient::from_endpoint_options(
      &custom_ep,
      MockHttp::new(vec![
        Ok(raw_response(200, HeaderMap::new(), b"async-ok")),
        Err(MockErr("async io error")),
      ]),
    )
    .unwrap()
    .with_signer(StaticSigner::new())
    .with_clock_offset_ms(-100);
    assert_eq!(async_client.endpoints().environment(), Environment::Testnet);
    assert_eq!(
      async_client.signer_public_key().unwrap().as_str(),
      TEST_PUBKEY
    );
    assert_eq!(async_client.clock().offset_ms(), -100);
    async_client.clock_mut().reset();
    assert_eq!(async_client.clock().offset_ms(), 0);
    let async_dbg = format!("{async_client:?}");
    assert!(async_dbg.contains("AsyncHttpClient"));
    assert!(async_dbg.contains(TEST_PUBKEY));
    assert!(!async_dbg.contains(TEST_SIG));

    let async_client = async_client
      .without_signer()
      .with_shared_signer(shared_signer);
    assert!(async_client.signer_public_key().is_some());
    let mut async_client = async_client.without_signer();
    assert!(async_client.signer_public_key().is_none());

    let resp = block_on(async_client.send_encoded(req.clone())).unwrap();
    assert_eq!(resp.body(), b"async-ok");
    let err = block_on(async_client.send_encoded(req)).unwrap_err();
    assert!(err.is_transport());
    assert!(err.to_string().contains("async io error"));
    assert_eq!(async_client.transport().requests.lock().unwrap().len(), 2);
    let _ = async_client.transport_mut();
    assert_eq!(async_client.into_transport().take_requests().len(), 2);

    // Clone check on both clients.
    #[derive(Clone)]
    struct CloneTransport;
    let c1 = SyncHttpClient::official(Environment::Mainnet, CloneTransport)
      .with_signer(StaticSigner::new());
    let c2 = c1.clone();
    assert_eq!(c1.signer_public_key(), c2.signer_public_key());

    let a1 = AsyncHttpClient::official(Environment::Testnet, CloneTransport)
      .with_signer(StaticSigner::new());
    let a2 = a1.clone();
    assert_eq!(a1.signer_public_key(), a2.signer_public_key());
  }

  #[cfg(feature = "ureq")]
  #[test]
  fn ureq_http_client_constructs_and_validates_options() {
    let mn = crate::UreqHttpClient::mainnet();
    assert_eq!(mn.endpoints().environment(), Environment::Mainnet);
    let tn = crate::UreqHttpClient::testnet();
    assert_eq!(tn.endpoints().environment(), Environment::Testnet);

    let custom = crate::UreqHttpClient::from_options(
      &EndpointOptions::official(Environment::Testnet),
      &tidecurl_transport::HttpClientOptions::new()
        .with_timeout(Duration::from_secs(5))
        .with_connect_timeout(Duration::from_secs(2))
        .with_user_agent("varcurl-ureq-test/1.0"),
    )
    .unwrap();
    assert_eq!(custom.endpoints().environment(), Environment::Testnet);

    let ep_err = crate::UreqHttpClient::from_options(
      &EndpointOptions::official(Environment::Mainnet).with_rest_base_url("ftp://invalid"),
      &tidecurl_transport::HttpClientOptions::new(),
    )
    .unwrap_err();
    assert!(ep_err.is_endpoint_config());

    let opt_err = crate::UreqHttpClient::from_options(
      &EndpointOptions::official(Environment::Mainnet),
      &tidecurl_transport::HttpClientOptions::new().with_timeout(Duration::ZERO),
    )
    .unwrap_err();
    assert!(opt_err.is_options());
  }

  #[cfg(feature = "reqwest")]
  #[test]
  fn reqwest_http_client_constructs_and_validates_options() {
    let mn = crate::ReqwestHttpClient::mainnet();
    assert_eq!(mn.endpoints().environment(), Environment::Mainnet);
    let tn = crate::ReqwestHttpClient::testnet();
    assert_eq!(tn.endpoints().environment(), Environment::Testnet);

    let custom = crate::ReqwestHttpClient::from_options(
      &EndpointOptions::official(Environment::Mainnet),
      &tidecurl_transport::HttpClientOptions::new()
        .with_timeout(Duration::from_secs(5))
        .with_connect_timeout(Duration::from_secs(2))
        .with_user_agent("varcurl-reqwest-test/1.0"),
    )
    .unwrap();
    assert_eq!(custom.endpoints().environment(), Environment::Mainnet);

    let ep_err = crate::ReqwestHttpClient::from_options(
      &EndpointOptions::official(Environment::Mainnet).with_rest_base_url("ftp://invalid"),
      &tidecurl_transport::HttpClientOptions::new(),
    )
    .unwrap_err();
    assert!(ep_err.is_endpoint_config());

    let opt_err = crate::ReqwestHttpClient::from_options(
      &EndpointOptions::official(Environment::Mainnet),
      &tidecurl_transport::HttpClientOptions::new().with_connect_timeout(Duration::ZERO),
    )
    .unwrap_err();
    assert!(opt_err.is_options());
  }
}

#[cfg(all(feature = "std", feature = "transport", feature = "serde"))]
mod transport_serde_tests {
  use core::{
    fmt,
    future::Future,
    pin::Pin,
    str::FromStr as _,
    task::{Context, Poll, Waker},
  };
  use std::{collections::VecDeque, sync::Mutex};

  use tidecurl_transport::{
    AsyncHttpTransport, BoxHttpFuture, RawHttpRequest, RawHttpResponse, SyncHttpTransport,
    http_types::{HeaderMap, StatusCode, Version},
  };
  use varcurl_proto::{
    DefaultJsonCodec, Environment, HttpMethod, PublicKeyHex, RequestSigner, SignRequestContext,
    SignatureHex, SignedHeaders, SigningError, X_REQUEST_TIMESTAMP_MS_HEADER,
    X_VARIATIONAL_KEY_HEADER, X_VARIATIONAL_SIGNATURE_HEADER,
    http::{GetInstrument, GetMarketStats, GetStatus, PlaceOrder},
  };
  use varcurl_types::{
    Decimal, Side, Utf8Bytes,
    order::{PlaceMarketOrder, PlaceOrderBody},
  };

  use crate::http::{AsyncHttpClient, SyncHttpClient};

  const TEST_PUBKEY: &str = "0x17cb79fb2b4120f2b1ec65e4198d6e08b28e813feb01e4a400839b85e18080ce";
  const TEST_SIG: &str = "0x220cd5edab6547e74fb79110fe4c2fcd9a6cbd014ce96874d5c527d3d2a51010d3712df3af73ec76d7223b8a8c16567613b6f658d3db2dfeed75d79d2d5f790f";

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
        .unwrap_or(Err(MockErr("no mock HTTP response queued")))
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

  struct TestSigner {
    key: PublicKeyHex,
    sig: SignatureHex,
    fail: bool,
  }

  impl TestSigner {
    fn ok() -> Self {
      Self {
        key: PublicKeyHex::parse(TEST_PUBKEY).unwrap(),
        sig: SignatureHex::parse(TEST_SIG).unwrap(),
        fail: false,
      }
    }

    fn failing() -> Self {
      Self {
        fail: true,
        ..Self::ok()
      }
    }
  }

  impl RequestSigner for TestSigner {
    fn public_key(&self) -> &PublicKeyHex {
      &self.key
    }

    fn sign_request(&self, ctx: &SignRequestContext<'_>) -> Result<SignedHeaders, SigningError> {
      if self.fail {
        return Err(SigningError::Backend(Utf8Bytes::from_static("kms offline")));
      }
      SignedHeaders::new(self.key.clone(), ctx.timestamp_ms(), self.sig.clone())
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

  #[test]
  fn sync_and_async_execute_public_signed_and_error_paths() {
    let stats_json = br#"{
      "total_volume_24h":"100",
      "cumulative_volume":"1000",
      "tvl":"500",
      "open_interest":"250",
      "num_markets":1,
      "loss_refund":{"pool_size":"0","refunded_24h":"0"},
      "listings":[]
    }"#;
    let placed_json = br#"{
      "placed":[{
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
      }]
    }"#;

    // Unsigned sync client executes public GetMarketStats, rejects authenticated GetStatus.
    let unsigned = SyncHttpClient::official(
      Environment::Mainnet,
      MockHttp::new(vec![Ok(raw_response(200, stats_json))]),
    );
    let stats = unsigned.execute(&GetMarketStats).unwrap();
    assert_eq!(stats.num_markets(), 1);
    assert!(
      unsigned
        .execute(&GetStatus)
        .unwrap_err()
        .is_missing_signer()
    );
    let reqs = unsigned.transport().take_requests();
    assert_eq!(reqs.len(), 1);
    assert!(!reqs[0].headers().contains_key(X_VARIATIONAL_KEY_HEADER));

    // Signed sync client executes authenticated status, 202 order placement, and decode/signing errors.
    let signed = SyncHttpClient::official(
      Environment::Testnet,
      MockHttp::new(vec![
        Ok(raw_response(200, br#"{"status":"ok"}"#)),
        Ok(raw_response(202, placed_json)),
        Ok(raw_response(
          429,
          br#"{"error_code":"rate_limited","error_message":"slow down","retry_after_ms":1500}"#,
        )),
      ]),
    )
    .with_signer(TestSigner::ok());
    let status = signed.execute(&GetStatus).unwrap();
    assert!(status.status().is_ok());

    let place = PlaceOrder::new(PlaceOrderBody::Market(PlaceMarketOrder::new(
      "BTC-PERP",
      Side::Buy,
      Decimal::from_str("0.1").unwrap(),
      Decimal::from_str("0.01").unwrap(),
    )));
    let placed = signed
      .execute_signed_at(&place, 1_790_000_000_123, &TestSigner::ok())
      .unwrap();
    assert_eq!(placed.len(), 1);

    let decode_err = signed.execute(&GetStatus).unwrap_err();
    assert!(decode_err.is_decode());
    assert!(
      signed
        .execute(&GetInstrument::new("   "))
        .unwrap_err()
        .is_encode()
    );

    let reqs = signed.transport().take_requests();
    assert_eq!(reqs.len(), 3);
    assert_eq!(reqs[1].method(), HttpMethod::Post);
    assert_eq!(
      reqs[1]
        .headers()
        .get(X_REQUEST_TIMESTAMP_MS_HEADER)
        .unwrap()
        .to_str()
        .unwrap(),
      "1790000000123"
    );
    assert!(
      reqs[1]
        .headers()
        .get(X_VARIATIONAL_SIGNATURE_HEADER)
        .unwrap()
        .is_sensitive()
    );

    // Signing failure on sync and async clients.
    let bad_sync = SyncHttpClient::official(Environment::Mainnet, MockHttp::new(vec![]))
      .with_signer(TestSigner::failing());
    assert!(bad_sync.execute(&GetStatus).unwrap_err().is_signing());

    // Async mirror: public, missing signer, execute_signed, execute_signed_with_codec, signing err.
    let async_unsigned = AsyncHttpClient::official(
      Environment::Mainnet,
      MockHttp::new(vec![
        Ok(raw_response(200, stats_json)),
        Ok(raw_response(200, br#"{"status":"ok"}"#)),
        Ok(raw_response(200, br#"{"status":"ok"}"#)),
      ]),
    );
    assert_eq!(
      block_on(async_unsigned.execute(&GetMarketStats))
        .unwrap()
        .num_markets(),
      1
    );
    assert!(
      block_on(async_unsigned.execute(&GetStatus))
        .unwrap_err()
        .is_missing_signer()
    );
    assert!(
      block_on(async_unsigned.execute_signed(&GetStatus, &TestSigner::ok()))
        .unwrap()
        .status()
        .is_ok()
    );
    assert!(
      block_on(async_unsigned.execute_signed_with_codec(
        &GetStatus,
        &DefaultJsonCodec::default(),
        1_790_000_000_555,
        &TestSigner::ok(),
      ))
      .unwrap()
      .status()
      .is_ok()
    );
    assert!(
      block_on(async_unsigned.execute_signed_at(&GetStatus, -1, &TestSigner::ok()))
        .unwrap_err()
        .is_signing()
    );
  }
}

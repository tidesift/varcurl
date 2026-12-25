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
    AuthScope, DecodeError, EncodedBody, EncodedRequest, EndpointHost, EndpointOptions, Endpoints,
    Environment, HttpMethod, HttpStatusError, PublicKeyHex, RateLimitBudget, RequestSigner,
    SignRequestContext, SignatureHex, SignedHeaders, SigningError, X_REQUEST_TIMESTAMP_MS_HEADER,
    X_VARIATIONAL_KEY_HEADER, X_VARIATIONAL_SIGNATURE_HEADER,
  };

  use crate::http::{
    AsyncHttpClient, FailedResponse, HttpClientError, SyncHttpClient, build_raw_request,
    parse_rate_limit_headers,
  };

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
    let parsed = parse_rate_limit_headers(resp.headers());
    assert_eq!(parsed.limit(), Some(60));
    assert_eq!(parsed.remaining(), Some(12));
    assert_eq!(parsed.reset_epoch_secs(), Some(1_790_000_060));
    assert_eq!(parsed.retry_after(), Some(Duration::from_secs(3)));
    assert_eq!(parsed.request_id().unwrap().as_str(), "req-xyz-789");

    // FailedResponse re-exports and From<FailedResponse<DecodeError>> into HttpClientError.
    let failed: FailedResponse<DecodeError> = resp
      .decode_with(|raw| {
        Err::<(), DecodeError>(DecodeError::HttpStatus(HttpStatusError::from_bytes(
          raw.status_code(),
          raw.body(),
        )))
      })
      .unwrap_err();
    let _: &crate::FailedResponse<DecodeError> = &failed;
    let _: &crate::transport::FailedResponse<DecodeError> = &failed;
    let client_err: HttpClientError<MockErr> = failed.into();
    assert!(client_err.is_decode());
    assert!(client_err.to_string().contains("(HTTP 429)"));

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
    time::Duration,
  };
  use std::{collections::VecDeque, error::Error as _, sync::Mutex};

  use tidecurl_transport::{
    AsyncHttpTransport, BoxHttpFuture, RawHttpRequest, RawHttpResponse, SyncHttpTransport,
    http_types::{
      HeaderMap, HeaderName, HeaderValue, StatusCode, Version,
      header::{CONTENT_TYPE, RETRY_AFTER, SET_COOKIE},
    },
  };
  use varcurl_proto::{
    DefaultJsonCodec, Environment, HttpMethod, PublicKeyHex, RateLimitBudget, RequestSigner,
    SignRequestContext, SignatureHex, SignedHeaders, SigningError, X_REQUEST_TIMESTAMP_MS_HEADER,
    X_VARIATIONAL_KEY_HEADER, X_VARIATIONAL_SIGNATURE_HEADER,
    http::{GetInstrument, GetMarketStats, GetStatus, PlaceOrder},
  };
  use varcurl_types::{
    Decimal, Side, Utf8Bytes,
    error::ErrorCode,
    order::{PlaceMarketOrder, PlaceOrderBody},
  };

  use crate::http::{AsyncHttpClient, HttpClientError, SyncHttpClient, parse_rate_limit_headers};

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
    raw_response_with_headers(status, HeaderMap::new(), body)
  }

  fn raw_response_with_headers(status: u16, headers: HeaderMap, body: &[u8]) -> RawHttpResponse {
    RawHttpResponse::new(
      StatusCode::from_u16(status).unwrap(),
      Version::HTTP_11,
      headers,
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
    let stats = unsigned.execute(&GetMarketStats).unwrap().into_body();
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
    let status = signed.execute(&GetStatus).unwrap().into_body();
    assert!(status.status().is_ok());

    let place = PlaceOrder::new(PlaceOrderBody::Market(PlaceMarketOrder::new(
      "BTC-PERP",
      Side::Buy,
      Decimal::from_str("0.1").unwrap(),
      Decimal::from_str("0.01").unwrap(),
    )));
    let placed_resp = signed
      .execute_signed_at(&place, 1_790_000_000_123, &TestSigner::ok())
      .unwrap();
    assert_eq!(placed_resp.status(), StatusCode::ACCEPTED);
    assert_eq!(placed_resp.into_body().len(), 1);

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
        .into_body()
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
        .into_body()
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
      .into_body()
      .status()
      .is_ok()
    );
    assert!(
      block_on(async_unsigned.execute_signed_at(&GetStatus, -1, &TestSigner::ok()))
        .unwrap_err()
        .is_signing()
    );
  }

  fn whole_answer_fixture_responses() -> Vec<Result<RawHttpResponse, MockErr>> {
    // 1. 429 with Retry-After, rate-limit headers, Set-Cookie, and Variational ErrorBody JSON.
    let mut headers_429 = HeaderMap::new();
    headers_429.insert(RETRY_AFTER, HeaderValue::from_static("5"));
    headers_429.insert(
      HeaderName::from_static("x-ratelimit-limit"),
      HeaderValue::from_static("60"),
    );
    headers_429.insert(
      HeaderName::from_static("x-ratelimit-remaining"),
      HeaderValue::from_static("0"),
    );
    headers_429.insert(
      HeaderName::from_static("x-ratelimit-reset"),
      HeaderValue::from_static("1790000060"),
    );
    headers_429.insert(
      HeaderName::from_static("x-request-id"),
      HeaderValue::from_static("req-429-limit"),
    );
    headers_429.insert(
      SET_COOKIE,
      HeaderValue::from_static("session=super-secret-cookie"),
    );
    let body_429 = br#"{"error_code":"rate_limited","error_message":"slow down","retry_after_ms":5000,"request_id":"req-429-limit"}"#;

    // 2. 202 with HTML page (e.g. WAF challenge).
    let mut headers_202 = HeaderMap::new();
    headers_202.insert(
      CONTENT_TYPE,
      HeaderValue::from_static("text/html; charset=utf-8"),
    );
    headers_202.insert(
      HeaderName::from_static("x-request-id"),
      HeaderValue::from_static("req-202-waf"),
    );
    let body_202 = b"<!doctype html><html><body>challenge required</body></html>";

    // 3. 200 with HTML page (e.g. proxy / captive portal).
    let mut headers_200_html = HeaderMap::new();
    headers_200_html.insert(CONTENT_TYPE, HeaderValue::from_static("text/html"));
    headers_200_html.insert(
      HeaderName::from_static("x-request-id"),
      HeaderValue::from_static("req-200-html"),
    );
    let body_200_html = b"<html><body>maintenance page</body></html>";

    // 4. 403 with HTML page (e.g. firewall block).
    let mut headers_403_html = HeaderMap::new();
    headers_403_html.insert(CONTENT_TYPE, HeaderValue::from_static("text/html"));
    headers_403_html.insert(
      HeaderName::from_static("x-request-id"),
      HeaderValue::from_static("req-403-waf"),
    );
    let body_403_html =
      b"<html><head><title>403 Forbidden</title></head><body>blocked</body></html>";

    // 5. 200 success with Variational rate-limit & correlation headers.
    let mut headers_200_ok = HeaderMap::new();
    headers_200_ok.insert(
      HeaderName::from_static("x-ratelimit-limit"),
      HeaderValue::from_static("60"),
    );
    headers_200_ok.insert(
      HeaderName::from_static("x-ratelimit-remaining"),
      HeaderValue::from_static("42"),
    );
    headers_200_ok.insert(
      HeaderName::from_static("x-ratelimit-reset"),
      HeaderValue::from_static("1790000060"),
    );
    headers_200_ok.insert(
      HeaderName::from_static("x-request-id"),
      HeaderValue::from_static("req-200-ok"),
    );

    vec![
      Ok(raw_response_with_headers(429, headers_429, body_429)),
      Ok(raw_response_with_headers(202, headers_202, body_202)),
      Ok(raw_response_with_headers(
        200,
        headers_200_html,
        body_200_html,
      )),
      Ok(raw_response_with_headers(
        403,
        headers_403_html,
        body_403_html,
      )),
      Ok(raw_response_with_headers(
        200,
        headers_200_ok,
        br#"{"status":"ok"}"#,
      )),
    ]
  }

  fn assert_429_failed(err: HttpClientError<MockErr>) {
    let HttpClientError::Decode(failed) = err else {
      panic!("expected Decode error, got {err:?}");
    };
    assert_eq!(failed.response().status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(failed.response().status_code(), 429);
    assert_eq!(
      failed.response().retry_after(),
      Some(Duration::from_secs(5))
    );
    assert_eq!(failed.error().error_code(), Some(&ErrorCode::RateLimited));
    assert!(failed.error().is_rate_limited());
    assert_eq!(failed.error().retry_after_ms(), Some(5000));
    assert!(failed.to_string().contains("(HTTP 429)"));
    assert!(failed.source().is_some());

    let dbg = format!("{failed:?}");
    assert!(!dbg.contains("super-secret-cookie"));
    let raw_dbg = format!("{:?}", failed.response());
    assert!(!raw_dbg.contains("super-secret-cookie"));
    assert!(!raw_dbg.contains("slow down"));

    let rl = parse_rate_limit_headers(failed.response().headers());
    assert_eq!(rl.limit(), Some(60));
    assert_eq!(rl.remaining(), Some(0));
    assert_eq!(rl.reset_epoch_secs(), Some(1_790_000_060));
    assert_eq!(rl.retry_after(), Some(Duration::from_secs(5)));
    assert_eq!(rl.request_id().unwrap().as_str(), "req-429-limit");

    let (decode_err, raw) = failed.into_parts();
    assert_eq!(decode_err.error_code(), Some(&ErrorCode::RateLimited));
    assert_eq!(raw.status_code(), 429);
  }

  fn assert_html_failed(
    err: HttpClientError<MockErr>,
    expected_status: StatusCode,
    expected_content_type: &str,
    expected_request_id: &str,
    expected_body: &[u8],
    expect_http_status_err: bool,
  ) {
    let HttpClientError::Decode(failed) = err else {
      panic!("expected Decode error, got {err:?}");
    };
    assert_eq!(failed.response().status(), expected_status);
    assert_eq!(failed.response().status_code(), expected_status.as_u16());
    assert_eq!(
      failed
        .response()
        .headers()
        .get(CONTENT_TYPE)
        .unwrap()
        .to_str()
        .unwrap(),
      expected_content_type
    );
    let rl = parse_rate_limit_headers(failed.response().headers());
    assert_eq!(rl.request_id().unwrap().as_str(), expected_request_id);
    assert_eq!(failed.response().body(), expected_body);
    if expect_http_status_err {
      assert!(failed.error().is_http_status());
      assert_eq!(failed.error().http_status(), Some(expected_status.as_u16()));
    } else {
      assert!(failed.error().is_json());
    }
  }

  fn assert_success_with_headers(
    response: tidecurl_transport::http_types::Response<varcurl_types::market::Status>,
  ) {
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.version(), Version::HTTP_11);
    assert_eq!(
      response
        .headers()
        .get("x-ratelimit-remaining")
        .unwrap()
        .to_str()
        .unwrap(),
      "42"
    );
    let rl = parse_rate_limit_headers(response.headers());
    assert_eq!(rl.limit(), Some(60));
    assert_eq!(rl.remaining(), Some(42));
    assert_eq!(rl.reset_epoch_secs(), Some(1_790_000_060));
    assert_eq!(rl.request_id().unwrap().as_str(), "req-200-ok");

    let mut budget = RateLimitBudget::default();
    budget.sync_from_headers(1_790_000_000_000, &rl);
    assert_eq!(budget.remaining(1_790_000_000_000), 42);

    assert!(response.into_body().status().is_ok());
  }

  #[test]
  fn sync_and_async_keep_the_whole_answer_on_success_and_failure() {
    // Sync client.
    let sync_client = SyncHttpClient::official(
      Environment::Mainnet,
      MockHttp::new(whole_answer_fixture_responses()),
    )
    .with_signer(TestSigner::ok());

    assert_429_failed(sync_client.execute(&GetStatus).unwrap_err());
    assert_html_failed(
      sync_client.execute(&GetStatus).unwrap_err(),
      StatusCode::ACCEPTED,
      "text/html; charset=utf-8",
      "req-202-waf",
      b"<!doctype html><html><body>challenge required</body></html>",
      false,
    );
    assert_html_failed(
      sync_client.execute(&GetStatus).unwrap_err(),
      StatusCode::OK,
      "text/html",
      "req-200-html",
      b"<html><body>maintenance page</body></html>",
      false,
    );
    assert_html_failed(
      sync_client.execute(&GetStatus).unwrap_err(),
      StatusCode::FORBIDDEN,
      "text/html",
      "req-403-waf",
      b"<html><head><title>403 Forbidden</title></head><body>blocked</body></html>",
      true,
    );
    assert_success_with_headers(sync_client.execute(&GetStatus).unwrap());

    // Async client mirror.
    let async_client = AsyncHttpClient::official(
      Environment::Mainnet,
      MockHttp::new(whole_answer_fixture_responses()),
    )
    .with_signer(TestSigner::ok());

    assert_429_failed(block_on(async_client.execute(&GetStatus)).unwrap_err());
    assert_html_failed(
      block_on(async_client.execute(&GetStatus)).unwrap_err(),
      StatusCode::ACCEPTED,
      "text/html; charset=utf-8",
      "req-202-waf",
      b"<!doctype html><html><body>challenge required</body></html>",
      false,
    );
    assert_html_failed(
      block_on(async_client.execute(&GetStatus)).unwrap_err(),
      StatusCode::OK,
      "text/html",
      "req-200-html",
      b"<html><body>maintenance page</body></html>",
      false,
    );
    assert_html_failed(
      block_on(async_client.execute(&GetStatus)).unwrap_err(),
      StatusCode::FORBIDDEN,
      "text/html",
      "req-403-waf",
      b"<html><head><title>403 Forbidden</title></head><body>blocked</body></html>",
      true,
    );
    assert_success_with_headers(block_on(async_client.execute(&GetStatus)).unwrap());
  }
}

mod core_tests {
  use core::str::FromStr;

  use crate::{
    ChildOrderSize, Decimal, MarginMode, OrderId, PricePrecision, Side, TradeId, TriggerBy,
    Utf8Bytes, VERSION, order::TriggerOrderSize, stats::ContractType,
  };

  #[test]
  fn version_is_non_empty() {
    assert!(!VERSION.is_empty());
  }

  #[test]
  fn decimal_preserves_trailing_zeros_and_arithmetic() {
    let a = Decimal::from_str("95000.50").unwrap();
    assert_eq!(std::format!("{a}"), "95000.50");
    assert_eq!(std::format!("{}", a.normalize()), "95000.5");
    assert!(a.is_positive());
    assert!(!a.is_negative());
    assert!(!a.is_zero());

    let neg = -a;
    assert!(neg.is_negative());
    assert_eq!(neg.abs(), a);
    assert!((a + neg).is_zero());
    assert_eq!(
      a.checked_sub(Decimal::from(5000u32)).unwrap(),
      Decimal::from_str("90000.50").unwrap()
    );
    assert_eq!(Decimal::TEN.checked_mul(Decimal::ONE), Some(Decimal::TEN));
    assert_eq!(Decimal::TEN.checked_div(Decimal::ZERO), None);
    assert!(Decimal::from_str("1e5").is_err());
    assert!(Decimal::from_str("not-a-number").is_err());
  }

  #[test]
  fn uuid_identifiers_round_trip() {
    let raw = "550e8400-e29b-41d4-a716-446655440000";
    let oid = OrderId::from_str(raw).unwrap();
    let tid = TradeId::try_from(raw).unwrap();
    assert_eq!(std::format!("{oid}"), raw);
    assert_eq!(std::format!("{tid}"), raw);
    assert_eq!(oid.as_uuid(), tid.as_uuid());
    assert!(OrderId::from_str("not-a-uuid").is_err());
    assert!(TradeId::from_str("not-a-uuid").is_err());
  }

  #[test]
  fn closed_enums_parse_and_display() {
    assert_eq!(Side::from_str("buy").unwrap(), Side::Buy);
    assert_eq!(Side::from_str("sell").unwrap(), Side::Sell);
    assert_eq!(Side::Buy.opposite(), Side::Sell);
    assert_eq!(Side::Sell.opposite(), Side::Buy);
    assert_eq!(Side::Buy, "buy");
    assert!("sell" == Side::Sell);
    assert!(Side::from_str("long").is_err());

    assert_eq!(TriggerBy::from_str("mark").unwrap(), TriggerBy::Mark);
    assert_eq!(TriggerBy::from_str("quote").unwrap(), TriggerBy::Quote);
    assert!(TriggerBy::from_str("index").is_err());

    assert_eq!(MarginMode::from_str("cross").unwrap(), MarginMode::Cross);
    assert_eq!(
      MarginMode::from_str("isolated").unwrap(),
      MarginMode::Isolated
    );
    assert!(MarginMode::from_str("portfolio").is_err());

    assert_eq!(ChildOrderSize::default(), ChildOrderSize::Parent);
    assert_eq!(
      ChildOrderSize::from_str("parent").unwrap(),
      ChildOrderSize::Parent
    );
    assert_eq!(
      ChildOrderSize::from_str("position").unwrap(),
      ChildOrderSize::Position
    );
    assert!(ChildOrderSize::from_str("all").is_err());

    assert_eq!(
      ContractType::from_str("perpetual").unwrap(),
      ContractType::Perpetual
    );
    assert_eq!(ContractType::from_str("swap").unwrap(), ContractType::Swap);
    assert!(ContractType::from_str("future").is_err());
  }

  #[test]
  fn price_precision_matches_openapi_examples() {
    let p = PricePrecision::new(2, 4, 6);
    assert_eq!(p.min_decimal_figures(), 2);
    assert_eq!(p.max_decimal_only_figures(), 4);
    assert_eq!(p.max_significant_figures(), 6);

    assert!(p.is_valid_price(Decimal::from_str("123456.78").unwrap()));
    assert!(p.is_valid_price(Decimal::from_str("123.456").unwrap()));
    assert!(!p.is_valid_price(Decimal::from_str("123.4567").unwrap()));
    assert!(p.is_valid_price(Decimal::from_str("0.001234").unwrap()));
    assert!(!p.is_valid_price(Decimal::from_str("0.0012345").unwrap()));

    // Trailing decimal zeros do not affect validation.
    assert!(p.is_valid_price(Decimal::from_str("123.456000").unwrap()));
    assert!(p.is_valid_price(Decimal::from_str("0.00123400").unwrap()));

    // Non-positive prices and negative rule bounds are rejected.
    assert!(!p.is_valid_price(Decimal::ZERO));
    assert!(!p.is_valid_price(Decimal::from_str("-1.5").unwrap()));
    assert!(!PricePrecision::new(-1, 4, 6).is_valid_price(Decimal::ONE));
  }

  #[test]
  fn trigger_order_size_parses_position_and_decimal() {
    let pos = TriggerOrderSize::from_str("position").unwrap();
    assert!(pos.is_position());
    assert_eq!(std::format!("{pos}"), "position");

    let fixed = TriggerOrderSize::try_from("0.25").unwrap();
    assert!(fixed.is_fixed());
    assert_eq!(fixed.unwrap_fixed(), Decimal::from_str("0.25").unwrap());
    assert_eq!(std::format!("{fixed}"), "0.25");

    assert!(TriggerOrderSize::from_str("invalid").is_err());
  }

  #[test]
  fn utf8_bytes_core_conversions_and_vitrina_view() {
    let empty = Utf8Bytes::new();
    assert!(empty.is_empty());
    assert_eq!(empty.as_str(), "");

    let static_dec = Utf8Bytes::from_static("95000.50");
    assert_eq!(vitrina::Viewable::view(&static_dec), "95000.50");
    assert_eq!(
      Decimal::try_from(static_dec).unwrap(),
      Decimal::from_str("95000.50").unwrap()
    );

    let buy = Utf8Bytes::from_static("buy");
    assert_eq!(Side::try_from(buy).unwrap(), Side::Buy);
    let sell = Utf8Bytes::copy_from_str("sell");
    assert_eq!(Side::try_from(sell).unwrap(), Side::Sell);

    let opt = Some(Utf8Bytes::from_static("world"));
    assert_eq!(vitrina::Viewable::view(&opt), Some("world"));
  }
}

#[cfg(feature = "serde")]
mod core_serde_tests {
  use core::str::FromStr;

  use crate::{
    ChildOrderSize, Decimal, MarginMode, OrderId, PricePrecision, Side, TradeId, TriggerBy,
    Utf8Bytes, order::TriggerOrderSize, stats::ContractType,
  };

  #[test]
  fn decimal_serde_requires_json_string() {
    let d: Decimal = serde_json::from_str(r#""123.450""#).unwrap();
    assert_eq!(serde_json::to_string(&d).unwrap(), r#""123.450""#);
    assert!(serde_json::from_str::<Decimal>("123.45").is_err());
  }

  #[test]
  fn core_primitives_round_trip_json() {
    let oid: OrderId = serde_json::from_str(r#""550e8400-e29b-41d4-a716-446655440000""#).unwrap();
    assert_eq!(
      serde_json::to_string(&oid).unwrap(),
      r#""550e8400-e29b-41d4-a716-446655440000""#
    );

    let tid: TradeId = serde_json::from_str(r#""660e8400-e29b-41d4-a716-446655440001""#).unwrap();
    assert_eq!(
      serde_json::to_string(&tid).unwrap(),
      r#""660e8400-e29b-41d4-a716-446655440001""#
    );

    assert_eq!(serde_json::to_string(&Side::Buy).unwrap(), r#""buy""#);
    assert_eq!(
      serde_json::to_string(&TriggerBy::Quote).unwrap(),
      r#""quote""#
    );
    assert_eq!(
      serde_json::to_string(&MarginMode::Isolated).unwrap(),
      r#""isolated""#
    );
    assert_eq!(
      serde_json::to_string(&ChildOrderSize::Position).unwrap(),
      r#""position""#
    );
    assert_eq!(
      serde_json::to_string(&ContractType::Swap).unwrap(),
      r#""swap""#
    );

    let t_pos: TriggerOrderSize = serde_json::from_str(r#""position""#).unwrap();
    assert_eq!(t_pos, TriggerOrderSize::Position);
    assert_eq!(serde_json::to_string(&t_pos).unwrap(), r#""position""#);

    let t_fixed: TriggerOrderSize = serde_json::from_str(r#""2.5""#).unwrap();
    assert_eq!(
      t_fixed,
      TriggerOrderSize::Fixed(Decimal::from_str("2.5").unwrap())
    );
    assert_eq!(serde_json::to_string(&t_fixed).unwrap(), r#""2.5""#);
  }

  #[test]
  fn price_precision_unknown_field_respects_strict_serde() {
    let raw = r#"{"min_decimal_figures":2,"max_decimal_only_figures":4,"max_significant_figures":6,"extra":1}"#;
    let res = serde_json::from_str::<PricePrecision>(raw);
    #[cfg(feature = "strict-serde")]
    assert!(res.is_err());
    #[cfg(not(feature = "strict-serde"))]
    assert_eq!(res.unwrap(), PricePrecision::new(2, 4, 6));
  }

  #[test]
  fn utf8_bytes_serde_round_trip_inline() {
    let s: Utf8Bytes = serde_json::from_str(r#""BTC-PERP""#).unwrap();
    assert_eq!(s.as_str(), "BTC-PERP");
    assert_eq!(serde_json::to_string(&s).unwrap(), r#""BTC-PERP""#);
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod heap_tests {
  use core::str::FromStr;

  use jiff::Timestamp;

  use crate::{
    ClientOrderId, Cursor, OrderId, Symbol, Utf8Bytes,
    error::{ErrorCode, ParseClientOrderIdError},
    order::{
      CancelOrderTarget, CancelOrdersTarget, CancelReason, HistoryQuery, ListOrdersQuery,
      OrderReason, RejectReason,
    },
  };

  #[test]
  fn client_order_id_validation() {
    let ok = ClientOrderId::new("my-bot:0001_A").unwrap();
    assert_eq!(ok.as_str(), "my-bot:0001_A");
    assert_eq!(ok, "my-bot:0001_A");

    let max_len = "a".repeat(ClientOrderId::MAX_LEN);
    assert!(ClientOrderId::try_from(max_len).is_ok());

    assert_eq!(
      ClientOrderId::from_str(""),
      Err(ParseClientOrderIdError::Empty)
    );
    assert_eq!(
      ClientOrderId::from_str(&"a".repeat(37)),
      Err(ParseClientOrderIdError::TooLong(37))
    );
    assert_eq!(
      ClientOrderId::from_str("bad id"),
      Err(ParseClientOrderIdError::InvalidByte(b' '))
    );
    assert_eq!(
      ClientOrderId::from_str("bad/id"),
      Err(ParseClientOrderIdError::InvalidByte(b'/'))
    );
  }

  #[test]
  fn query_builders_and_selectors() {
    assert!(ListOrdersQuery::default().is_all());
    let by_sym = ListOrdersQuery::from(Symbol::from("BTC-PERP"));
    assert_eq!(by_sym.unwrap_symbol_ref(), "BTC-PERP");

    let cid = ClientOrderId::new("bot:1").unwrap();
    let by_cid = ListOrdersQuery::from(cid.clone());
    assert_eq!(by_cid.unwrap_client_order_id_ref().as_str(), "bot:1");

    let oid = OrderId::from_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
    assert_eq!(CancelOrderTarget::from(oid).unwrap_order_id(), oid);
    assert_eq!(
      CancelOrderTarget::from(cid)
        .unwrap_client_order_id_ref()
        .as_str(),
      "bot:1"
    );

    assert!(CancelOrdersTarget::All.is_all());
    assert_eq!(
      CancelOrdersTarget::from(Symbol::from("ETH-PERP")).unwrap_symbol_ref(),
      "ETH-PERP"
    );

    let ts = Timestamp::from_millisecond(1_790_000_000_000).unwrap();
    let q = HistoryQuery::default()
      .with_symbol("BTC-PERP")
      .with_start(ts)
      .with_end(ts)
      .with_limit(HistoryQuery::MAX_LIMIT)
      .with_cursor(Cursor::from("abc"));
    assert_eq!(q.symbol().unwrap(), "BTC-PERP");
    assert_eq!(q.start(), Some(ts));
    assert_eq!(q.end(), Some(ts));
    assert_eq!(q.limit(), Some(500));
    assert_eq!(q.cursor().unwrap(), "abc");
  }

  #[test]
  fn order_reason_dispatches_disjoint_reject_and_cancel_vocabularies() {
    let rej = OrderReason::from("quote_unavailable");
    assert_eq!(rej, OrderReason::Reject(RejectReason::QuoteUnavailable));
    assert_eq!(rej.as_str(), "quote_unavailable");

    let can = OrderReason::from("parent_canceled");
    assert_eq!(can, OrderReason::Cancel(CancelReason::ParentCanceled));
    assert_eq!(can.as_str(), "parent_canceled");

    let other = OrderReason::from("future_reason");
    assert!(other.is_other());
    assert_eq!(other.as_str(), "future_reason");
  }

  #[test]
  fn all_known_error_codes_round_trip_str() {
    let codes = [
      "not_found",
      "method_not_allowed",
      "request_timeout",
      "outcome_unknown",
      "invalid_query",
      "invalid_path",
      "invalid_body",
      "validation_failed",
      "invalid_cursor",
      "body_too_large",
      "unknown_symbol",
      "missing_credentials",
      "malformed_credentials",
      "timestamp_out_of_window",
      "unknown_key",
      "invalid_signature",
      "key_revoked",
      "key_expired",
      "insufficient_scope",
      "replayed_request",
      "ip_not_allowed",
      "rate_limited",
      "overloaded",
      "account_not_found",
      "account_pending",
      "invalid_price_increment",
      "market_not_trading",
      "market_status_unavailable",
      "instrument_not_permitted",
      "instrument_not_supported",
      "reduce_only_required",
      "no_position_to_reduce",
      "reduce_only_wrong_side",
      "reduce_only_exceeds_position",
      "invalid_trigger_price",
      "conflicting_order",
      "too_many_orders",
      "too_many_resting_orders",
      "below_min_notional",
      "above_max_notional",
      "invalid_size_increment",
      "market_limit_exceeded",
      "risk_check_unavailable",
      "size_exceeds_liquidity",
      "quote_unavailable",
      "duplicate_client_order_id",
      "order_not_found",
      "order_filled",
      "order_rejected",
      "order_queued",
      "service_unavailable",
      "internal_error",
    ];
    for code in codes {
      let parsed = ErrorCode::from(code);
      assert!(
        !parsed.is_other(),
        "expected known ErrorCode variant for {code}"
      );
      assert_eq!(parsed.as_str(), code);
    }
  }

  #[test]
  fn utf8_bytes_newtypes_and_open_enums() {
    let sym_static = Symbol::from_static("BTC-PERP");
    assert_eq!(sym_static.as_str(), "BTC-PERP");
    assert_eq!(sym_static, Symbol::new(Utf8Bytes::from_static("BTC-PERP")));
    let owned_sym = Symbol::from(std::string::String::from("ETH-PERP"));
    assert_eq!(owned_sym, "ETH-PERP");
    let raw_sym = Utf8Bytes::from(owned_sym);
    assert_eq!(raw_sym.as_str(), "ETH-PERP");

    let non_static = std::string::String::from("bot:non_static_1");
    let cid_ref = ClientOrderId::new(non_static.as_str()).unwrap();
    assert_eq!(cid_ref.as_str(), "bot:non_static_1");
    let cid_utf8 = ClientOrderId::try_from(Utf8Bytes::from_static("bot:utf8_2")).unwrap();
    assert_eq!(Utf8Bytes::from(cid_utf8).as_str(), "bot:utf8_2");

    let known_err = ErrorCode::from(Utf8Bytes::from_static("rate_limited"));
    assert_eq!(known_err, ErrorCode::RateLimited);
    let other_err = ErrorCode::from(Utf8Bytes::from_static("future_code"));
    assert!(other_err.is_other());
    assert_eq!(other_err.as_str(), "future_code");
    let owned_other = ErrorCode::from(std::string::String::from(
      "long_future_error_code_exceeding_thirty_inline_bytes",
    ));
    assert!(owned_other.is_other());
    assert_eq!(
      owned_other.as_str(),
      "long_future_error_code_exceeding_thirty_inline_bytes"
    );
  }
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
mod wire_fixture_tests {
  use core::str::FromStr;

  use crate::{
    ChildOrderSize, ClientOrderId, Decimal, MarginMode, Page, Side, TriggerBy,
    account::{Account, Position},
    error::{ErrorBody, ErrorCode},
    fill::{Fill, TradeType},
    market::{ApiStatus, Instrument, MarketStatus, Status, Ticker},
    order::{
      AccountLimit, CancelReason, CanceledOrders, ChildOrderBody, Order, OrderStatus, OrderType,
      PlaceLimitOrder, PlaceMarketOrder, PlaceOrderBody, PlaceStopLossOrder, PlaceTakeProfitOrder,
      PlacedOrders, RejectReason, TriggerOrderSize,
    },
    stats::{ContractType, MarketStats},
  };

  #[test]
  fn live_mainnet_stats_fixture_round_trips() {
    let raw = include_str!("../tests/fixtures/live_mainnet_stats.json");
    let stats: MarketStats = serde_json::from_str(raw).unwrap();
    assert_eq!(stats.num_markets(), 600);
    assert_eq!(stats.listings().len(), 4);
    assert_eq!(stats.loss_refund().pool_size(), Decimal::ZERO);
    assert_eq!(
      stats.open_interest(),
      Decimal::from_str("1132618622.9472275613660689445").unwrap()
    );

    let btc = &stats.listings()[0];
    assert_eq!(btc.ticker(), "BTC-PERP");
    assert_eq!(btc.contract_type(), ContractType::Perpetual);
    assert_eq!(btc.name(), Some("Bitcoin"));
    assert!(btc.funding().unwrap().is_perpetual());
    assert!(btc.quotes().unwrap().size_1m().is_some());

    let xau = &stats.listings()[1];
    assert_eq!(xau.ticker(), "XAU-SWAP");
    assert_eq!(xau.contract_type(), ContractType::Swap);
    let swap_funding = xau.funding().unwrap().unwrap_swap_ref();
    assert_eq!(swap_funding.interval_seconds(), 86_400);
    assert!(swap_funding.last().is_some());
    assert!(swap_funding.next().is_some());

    let trx = &stats.listings()[2];
    assert_eq!(trx.ticker(), "TRX-PERP");
    assert!(trx.quotes().unwrap().size_1m().is_none());

    let cocoa = &stats.listings()[3];
    assert_eq!(cocoa.ticker(), "COCOA-SWAP");
    assert!(cocoa.quotes().is_none());
    assert!(cocoa.base_spread_bps().is_none());

    let reserialized = serde_json::to_string(&stats).unwrap();
    let reparsed: MarketStats = serde_json::from_str(&reserialized).unwrap();
    assert_eq!(reparsed, stats);
  }

  #[test]
  fn live_error_body_fixtures_round_trip() {
    let raw = include_str!("../tests/fixtures/live_error_bodies.json");
    let errors: std::vec::Vec<ErrorBody> = serde_json::from_str(raw).unwrap();
    assert_eq!(errors.len(), 6);
    assert_eq!(errors[0].error_code(), &ErrorCode::MissingCredentials);
    assert!(errors[0].request_id().is_some());
    assert_eq!(errors[1].error_code(), &ErrorCode::MalformedCredentials);
    assert_eq!(errors[2].error_code(), &ErrorCode::TimestampOutOfWindow);
    assert_eq!(errors[2].server_time_ms(), Some(1_796_621_764_986));
    assert!(errors[2].server_time().is_some());
    assert_eq!(errors[3].error_code(), &ErrorCode::UnknownKey);
    assert_eq!(errors[4].error_code(), &ErrorCode::NotFound);
    assert!(errors[4].request_id().is_none());
    assert_eq!(errors[5].error_code(), &ErrorCode::IpNotAllowed);

    let reserialized = serde_json::to_string(&errors).unwrap();
    let reparsed: std::vec::Vec<ErrorBody> = serde_json::from_str(&reserialized).unwrap();
    assert_eq!(reparsed, errors);
  }

  #[test]
  fn openapi_status_instrument_and_ticker_fixtures() {
    let status: Status = serde_json::from_str(r#"{"status":"ok"}"#).unwrap();
    assert_eq!(status.status(), &ApiStatus::Ok);

    let instruments: Page<Instrument> = serde_json::from_str(
      r#"{
        "results": [
          {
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
          },
          {
            "symbol": "XAU-SWAP",
            "underlying": "XAU",
            "settlement_asset": "USDC",
            "contract_multiplier": 1,
            "price_precision": {
              "min_decimal_figures": 2,
              "max_decimal_only_figures": 4,
              "max_significant_figures": 6
            },
            "min_notional": "10",
            "close_only": true,
            "margin_modes": ["isolated"],
            "status": "closed",
            "size_step": null,
            "next_open_at": 1796700000000,
            "next_close_at": 1796780000000,
            "scheduled_delist_at": 1800000000000
          }
        ]
      }"#,
    )
    .unwrap();
    assert_eq!(instruments.len(), 2);
    assert!(!instruments.is_empty());
    assert!(instruments.next_cursor().is_none());
    assert_eq!(instruments.results()[0].underlying(), "BTC");
    assert_eq!(instruments.results()[0].settlement_asset(), "USDC");
    assert_eq!(instruments.results()[0].status(), Some(&MarketStatus::Open));
    assert_eq!(
      instruments.results()[1].margin_modes(),
      &[MarginMode::Isolated]
    );
    assert!(instruments.results()[1].scheduled_delist_at().is_some());

    let tickers: Page<Ticker> = serde_json::from_str(
      r#"{
        "results": [
          {
            "symbol": "BTC-PERP",
            "mark_price": "95000.25",
            "index_price": "95001.00",
            "updated_at": 1796621764986
          },
          {
            "symbol": "NEW-PERP",
            "mark_price": null,
            "index_price": null,
            "updated_at": null
          }
        ]
      }"#,
    )
    .unwrap();
    assert_eq!(tickers.len(), 2);
    assert!(tickers.results()[0].mark_price().is_some());
    assert!(tickers.results()[1].mark_price().is_none());
  }

  #[test]
  fn openapi_account_and_position_fixtures() {
    let account: Account = serde_json::from_str(
      r#"{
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
        "isolated": [
          {
            "symbol": "XAU-SWAP",
            "allocated": "2500.00",
            "balance": "2500.00",
            "initial_margin": "500.00",
            "maintenance_margin": "250.00",
            "available": "11250.50"
          }
        ]
      }"#,
    )
    .unwrap();
    assert_eq!(account.equity(), Decimal::from_str("12500.50").unwrap());
    assert_eq!(account.isolated().len(), 1);
    assert_eq!(account.isolated()[0].symbol(), "XAU-SWAP");

    let positions: Page<Position> = serde_json::from_str(
      r#"{
        "results": [
          {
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
          },
          {
            "symbol": "ETH-PERP",
            "size": "0",
            "entry_price": null,
            "mark_price": null,
            "unrealized_pnl": "0",
            "realized_pnl": "0",
            "cum_funding": "0",
            "initial_margin": "0",
            "maintenance_margin": "0",
            "liquidation_price": null,
            "margin_mode": "isolated",
            "leverage": "10",
            "isolated_margin": "100",
            "opened_at": null,
            "updated_at": null
          }
        ]
      }"#,
    )
    .unwrap();
    assert!(positions.results()[0].is_long());
    assert!(!positions.results()[0].is_short());
    assert!(positions.results()[1].is_flat());
    assert_eq!(positions.results()[1].margin_mode(), MarginMode::Isolated);
  }

  #[test]
  fn openapi_place_order_bodies_preserve_required_null_max_slippage() {
    // Official example from docs: limit order with attached stop-loss carrying `max_slippage: null`.
    let raw_limit = r#"{
      "type": "limit",
      "symbol": "BTC-PERP",
      "side": "buy",
      "size": "1",
      "price": "10000",
      "trigger_by": "mark",
      "max_slippage": "0.01",
      "client_order_id": "my-bot:0001",
      "stop_loss": {
        "trigger_price": "1000",
        "trigger_by": "mark",
        "max_slippage": null
      }
    }"#;
    let body: PlaceOrderBody = serde_json::from_str(raw_limit).unwrap();
    assert!(body.is_limit());
    let serialized = serde_json::to_string(&body).unwrap();
    assert!(serialized.contains(r#""max_slippage":null"#));
    assert!(serialized.contains(r#""type":"limit""#));

    // Constructing a limit order with `max_slippage: None` must emit `"max_slippage":null`.
    let limit_null = PlaceOrderBody::from(
      PlaceLimitOrder::new(
        "ETH-PERP",
        Side::Sell,
        Decimal::from(2u32),
        Decimal::from(3500u32),
        TriggerBy::Quote,
        None,
      )
      .with_reduce_only(true)
      .with_take_profit(
        ChildOrderBody::new(Decimal::from(3000u32), TriggerBy::Mark, None)
          .with_size(ChildOrderSize::Position),
      ),
    );
    let json_limit = serde_json::to_string(&limit_null).unwrap();
    assert!(json_limit.contains(r#""max_slippage":null"#));
    assert_eq!(
      serde_json::from_str::<PlaceOrderBody>(&json_limit).unwrap(),
      limit_null
    );

    let market = PlaceOrderBody::from(
      PlaceMarketOrder::new(
        "BTC-PERP",
        Side::Buy,
        Decimal::from_str("0.1").unwrap(),
        Decimal::from_str("0.005").unwrap(),
      )
      .with_client_order_id(ClientOrderId::new("mkt:1").unwrap()),
    );
    let json_market = serde_json::to_string(&market).unwrap();
    assert!(json_market.contains(r#""type":"market""#));
    assert_eq!(
      serde_json::from_str::<PlaceOrderBody>(&json_market).unwrap(),
      market
    );

    let tp = PlaceOrderBody::from(PlaceTakeProfitOrder::new(
      "BTC-PERP",
      Side::Sell,
      TriggerOrderSize::Position,
      Decimal::from(110_000u32),
      TriggerBy::Mark,
      None,
    ));
    let json_tp = serde_json::to_string(&tp).unwrap();
    assert!(json_tp.contains(r#""type":"take_profit""#));
    assert!(json_tp.contains(r#""size":"position""#));
    assert!(json_tp.contains(r#""max_slippage":null"#));
    assert_eq!(
      serde_json::from_str::<PlaceOrderBody>(&json_tp).unwrap(),
      tp
    );

    let sl = PlaceOrderBody::from(PlaceStopLossOrder::new(
      "BTC-PERP",
      Side::Sell,
      Decimal::from_str("0.5").unwrap(),
      Decimal::from(80_000u32),
      TriggerBy::Quote,
      Some(Decimal::from_str("0.02").unwrap()),
    ));
    let json_sl = serde_json::to_string(&sl).unwrap();
    assert!(json_sl.contains(r#""type":"stop_loss""#));
    assert_eq!(
      serde_json::from_str::<PlaceOrderBody>(&json_sl).unwrap(),
      sl
    );
  }

  #[test]
  fn openapi_order_lifecycle_fills_and_rich_error_body_fixtures() {
    let placed: PlacedOrders = serde_json::from_str(
      r#"{
        "placed": [
          {
            "order_id": "550e8400-e29b-41d4-a716-446655440000",
            "client_order_id": "my-bot:0001",
            "parent_order_id": null,
            "symbol": "BTC-PERP",
            "side": "buy",
            "size": "1",
            "reduce_only": false,
            "max_slippage": "0.01",
            "created_at": 1796621764000,
            "type": "limit",
            "status": "open",
            "price": "10000",
            "trigger_by": "mark"
          },
          {
            "order_id": "550e8400-e29b-41d4-a716-446655440001",
            "client_order_id": null,
            "parent_order_id": "550e8400-e29b-41d4-a716-446655440000",
            "symbol": "BTC-PERP",
            "side": "sell",
            "size": null,
            "reduce_only": true,
            "max_slippage": null,
            "created_at": 1796621764001,
            "type": "stop_loss",
            "status": "untriggered",
            "trigger_price": "1000",
            "trigger_by": "mark"
          }
        ]
      }"#,
    )
    .unwrap();
    assert_eq!(placed.len(), 2);
    assert!(placed.placed()[0].status().is_active());
    assert_eq!(placed.placed()[1].order_type(), &OrderType::StopLoss);

    let rejected: Order = serde_json::from_str(
      r#"{
        "order_id": "550e8400-e29b-41d4-a716-446655440002",
        "client_order_id": "rej:1",
        "parent_order_id": null,
        "symbol": "BTC-PERP",
        "side": "buy",
        "size": "100",
        "reduce_only": false,
        "max_slippage": "0.01",
        "created_at": 1796621765000,
        "type": "market",
        "status": "rejected",
        "reason": "account_limit_exceeded",
        "detail": {
          "limit": "gross_notional",
          "max": "1000000",
          "value": "9500000"
        }
      }"#,
    )
    .unwrap();
    assert!(rejected.status().is_terminal());
    assert_eq!(
      rejected.reject_reason(),
      Some(&RejectReason::AccountLimitExceeded)
    );
    assert!(rejected.cancel_reason().is_none());
    assert_eq!(
      rejected.detail().unwrap().limit(),
      &AccountLimit::GrossNotional
    );

    let canceled: CanceledOrders = serde_json::from_str(
      r#"{
        "canceled": [
          {
            "order_id": "550e8400-e29b-41d4-a716-446655440003",
            "client_order_id": null,
            "parent_order_id": null,
            "symbol": "BTC-PERP",
            "side": "sell",
            "size": "1",
            "reduce_only": false,
            "max_slippage": null,
            "created_at": 1796621766000,
            "type": "stop_limit",
            "status": "canceled",
            "price": "90000",
            "trigger_price": "91000",
            "trigger_by": "quote",
            "reason": "user_canceled"
          }
        ]
      }"#,
    )
    .unwrap();
    assert_eq!(canceled.len(), 1);
    assert_eq!(
      canceled.canceled()[0].cancel_reason(),
      Some(&CancelReason::UserCanceled)
    );
    assert_eq!(canceled.canceled()[0].order_type(), &OrderType::StopLimit);

    let filled: Order = serde_json::from_str(
      r#"{
        "order_id": "550e8400-e29b-41d4-a716-446655440004",
        "client_order_id": "fill:1",
        "parent_order_id": null,
        "symbol": "BTC-PERP",
        "side": "buy",
        "size": "0.5",
        "reduce_only": false,
        "max_slippage": "0.01",
        "created_at": 1796621767000,
        "type": "market",
        "status": "filled",
        "fill_price": "95012.34"
      }"#,
    )
    .unwrap();
    assert_eq!(filled.status(), &OrderStatus::Filled);
    assert_eq!(
      filled.fill_price(),
      Some(Decimal::from_str("95012.34").unwrap())
    );

    let fills: Page<Fill> = serde_json::from_str(
      r#"{
        "results": [
          {
            "trade_id": "660e8400-e29b-41d4-a716-446655440000",
            "order_id": "550e8400-e29b-41d4-a716-446655440004",
            "client_order_id": "fill:1",
            "symbol": "BTC-PERP",
            "type": "trade",
            "side": "buy",
            "size": "0.5",
            "price": "95012.34",
            "created_at": 1796621767500
          },
          {
            "trade_id": "660e8400-e29b-41d4-a716-446655440001",
            "order_id": null,
            "client_order_id": null,
            "symbol": null,
            "type": "liquidation",
            "side": "sell",
            "size": "0.5",
            "price": "80000.00",
            "created_at": 1796621768000
          }
        ],
        "next": "cursor_older",
        "prev": "cursor_newer"
      }"#,
    )
    .unwrap();
    assert_eq!(fills.len(), 2);
    assert_eq!(fills.results()[0].trade_type(), &TradeType::Trade);
    assert_eq!(fills.results()[1].trade_type(), &TradeType::Liquidation);
    assert!(fills.results()[1].order_id().is_none());
    assert_eq!(fills.next_cursor().unwrap(), "cursor_older");
    assert_eq!(fills.prev_cursor().unwrap(), "cursor_newer");

    let rich_err: ErrorBody = serde_json::from_str(
      r#"{
        "error_code": "validation_failed",
        "error_message": "one or more fields failed validation",
        "request_id": "req-123",
        "retry_after_ms": 1500,
        "error_fields": [{"field": "take_profit.trigger_price", "code": "invalid_decimal"}],
        "order": {
          "order_id": "550e8400-e29b-41d4-a716-446655440004",
          "client_order_id": "fill:1",
          "parent_order_id": null,
          "symbol": "BTC-PERP",
          "side": "buy",
          "size": "0.5",
          "reduce_only": false,
          "max_slippage": "0.01",
          "created_at": 1796621767000,
          "type": "market",
          "status": "queued"
        }
      }"#,
    )
    .unwrap();
    assert_eq!(rich_err.error_code(), &ErrorCode::ValidationFailed);
    assert_eq!(
      rich_err.error_message(),
      "one or more fields failed validation"
    );
    assert_eq!(rich_err.retry_after().unwrap().as_millis(), 1500);
    assert_eq!(
      rich_err.error_fields().unwrap()[0].field(),
      "take_profit.trigger_price"
    );
    assert_eq!(
      rich_err.error_fields().unwrap()[0].code(),
      "invalid_decimal"
    );
    assert_eq!(rich_err.order().unwrap().status(), &OrderStatus::Queued);
  }

  #[test]
  fn strict_serde_enforces_unknown_fields_and_open_enum_variants() {
    let unknown_field = r#"{"status":"ok","unexpected_field":true}"#;
    let status_res = serde_json::from_str::<Status>(unknown_field);
    #[cfg(feature = "strict-serde")]
    assert!(status_res.is_err());
    #[cfg(not(feature = "strict-serde"))]
    assert_eq!(status_res.unwrap().status(), &ApiStatus::Ok);

    let unknown_variant = r#"{"error_code":"future_venue_error","error_message":"new error"}"#;
    let err_res = serde_json::from_str::<ErrorBody>(unknown_variant);
    #[cfg(feature = "strict-serde")]
    assert!(err_res.is_err());
    #[cfg(not(feature = "strict-serde"))]
    {
      let parsed = err_res.unwrap();
      assert!(parsed.error_code().is_other());
      assert_eq!(parsed.error_code().as_str(), "future_venue_error");
      let round_trip = serde_json::to_string(&parsed).unwrap();
      assert!(round_trip.contains(r#""error_code":"future_venue_error""#));
    }

    let unknown_place_field = r#"{
      "type": "market",
      "symbol": "BTC-PERP",
      "side": "buy",
      "size": "1",
      "max_slippage": "0.01",
      "extra": 123
    }"#;
    let place_res = serde_json::from_str::<PlaceOrderBody>(unknown_place_field);
    #[cfg(feature = "strict-serde")]
    assert!(place_res.is_err());
    #[cfg(not(feature = "strict-serde"))]
    assert!(place_res.unwrap().is_market());
  }
}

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

  fn hash_of<T: core::hash::Hash>(value: &T) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    value.hash(&mut hasher);
    core::hash::Hasher::finish(&hasher)
  }

  fn assert_str_eq(actual: &str, expected: &str) {
    assert_eq!(actual, expected);
  }

  fn assert_closed_str_enum<T, E>(variants: &[(&str, T)], invalid: &str)
  where
    T: Copy
      + core::fmt::Debug
      + core::fmt::Display
      + Eq
      + core::hash::Hash
      + AsRef<str>
      + FromStr<Err = E>
      + for<'a> TryFrom<&'a str, Error = E>
      + TryFrom<Utf8Bytes, Error = E>
      + PartialEq<str>
      + for<'a> PartialEq<&'a str>,
    E: core::fmt::Debug + core::fmt::Display + PartialEq,
    str: PartialEq<T>,
    for<'a> &'a str: PartialEq<T>,
  {
    for &(wire, expected) in variants {
      assert_eq!(T::from_str(wire).unwrap(), expected);
      assert_eq!(T::try_from(wire).unwrap(), expected);
      assert_eq!(
        T::try_from(Utf8Bytes::copy_from_str(wire)).unwrap(),
        expected
      );
      assert_str_eq(expected.as_ref(), wire);
      assert_eq!(std::format!("{expected}"), wire);
      assert!(!std::format!("{expected:?}").is_empty());
      assert_eq!(hash_of(&expected), hash_of(&T::from_str(wire).unwrap()));
      assert!(<T as PartialEq<str>>::eq(&expected, wire));
      assert!(!<T as PartialEq<str>>::eq(&expected, invalid));
      assert!(<T as PartialEq<&str>>::eq(&expected, &wire));
      assert!(!<T as PartialEq<&str>>::eq(&expected, &invalid));
      assert!(<str as PartialEq<T>>::eq(wire, &expected));
      assert!(!<str as PartialEq<T>>::eq(invalid, &expected));
      assert!(<&str as PartialEq<T>>::eq(&wire, &expected));
      assert!(!<&str as PartialEq<T>>::eq(&invalid, &expected));
    }

    let err_from_str = T::from_str(invalid).unwrap_err();
    let err_try_str = T::try_from(invalid).unwrap_err();
    let err_try_utf8 = T::try_from(Utf8Bytes::copy_from_str(invalid)).unwrap_err();
    assert_eq!(err_from_str, err_try_str);
    assert_eq!(err_from_str, err_try_utf8);
    assert!(!std::format!("{err_from_str}").is_empty());
  }

  #[test]
  fn decimal_arithmetic_conversions_and_ordering() {
    assert_eq!(Decimal::default(), Decimal::ZERO);
    assert!(Decimal::ZERO.is_zero());
    assert!(!Decimal::ZERO.is_positive());
    assert!(!Decimal::ZERO.is_negative());
    assert!(!Decimal::ONE.is_zero());
    assert!(Decimal::ONE.is_positive());
    assert!(!Decimal::ONE.is_negative());
    assert!(!(-Decimal::ONE).is_positive());
    assert!((-Decimal::ONE).is_negative());

    assert_eq!(Decimal::from(1u8), Decimal::ONE);
    assert_eq!(Decimal::from(10u16), Decimal::TEN);
    assert_eq!(Decimal::from(10u32), Decimal::TEN);
    assert_eq!(Decimal::from(10u64), Decimal::TEN);
    assert_eq!(Decimal::from(-1i8), -Decimal::ONE);
    assert_eq!(Decimal::from(-10i16), -Decimal::TEN);
    assert_eq!(Decimal::from(-10i32), -Decimal::TEN);
    assert_eq!(Decimal::from(-10i64), -Decimal::TEN);

    assert_eq!(
      Decimal::ONE.checked_add(Decimal::TEN),
      Some(Decimal::from(11u8))
    );
    assert_eq!(
      Decimal::TEN.checked_div(Decimal::from(2u8)),
      Some(Decimal::from(5u8))
    );
    assert_eq!(Decimal::TEN - Decimal::ONE, Decimal::from(9u8));

    let max = Decimal::from_str("79228162514264337593543950335").unwrap();
    assert_eq!(max.checked_add(Decimal::ONE), None);
    assert_eq!((-max).checked_sub(Decimal::ONE), None);
    assert_eq!(max.checked_mul(Decimal::TEN), None);

    assert_eq!(
      Decimal::try_from("42.50").unwrap(),
      Decimal::from_str("42.50").unwrap()
    );
    let err = Decimal::try_from("bad").unwrap_err();
    assert!(!std::format!("{err}").is_empty());
    assert!(Decimal::try_from(Utf8Bytes::from_static("bad")).is_err());

    assert!(Decimal::ONE < Decimal::TEN);
    assert_eq!(hash_of(&Decimal::ONE), hash_of(&Decimal::from(1i8)));
  }

  #[test]
  fn uuid_identifiers_conversions_and_traits() {
    let raw_a = "550e8400-e29b-41d4-a716-446655440000";
    let raw_b = "660e8400-e29b-41d4-a716-446655440001";
    let uuid_a = uuid::Uuid::parse_str(raw_a).unwrap();
    let uuid_b = uuid::Uuid::parse_str(raw_b).unwrap();

    let oid_a = OrderId::new(uuid_a);
    let oid_b = OrderId::from(uuid_b);
    assert_eq!(OrderId::try_from(raw_a).unwrap(), oid_a);
    assert_eq!(oid_a.as_uuid(), uuid_a);
    assert_eq!(oid_a.as_ref(), &uuid_a);
    assert_eq!(uuid::Uuid::from(oid_a), uuid_a);
    assert!(oid_a < oid_b);
    assert_eq!(hash_of(&oid_a), hash_of(&OrderId::from_str(raw_a).unwrap()));
    let oid_err = OrderId::try_from("invalid").unwrap_err();
    assert!(!std::format!("{oid_err}").is_empty());

    let tid_a = TradeId::new(uuid_a);
    let tid_b = TradeId::from(uuid_b);
    assert_eq!(TradeId::from_str(raw_a).unwrap(), tid_a);
    assert_eq!(tid_a.as_uuid(), uuid_a);
    assert_eq!(tid_a.as_ref(), &uuid_a);
    assert_eq!(uuid::Uuid::from(tid_a), uuid_a);
    assert!(tid_a < tid_b);
    assert_eq!(hash_of(&tid_a), hash_of(&TradeId::try_from(raw_a).unwrap()));
    let tid_err = TradeId::try_from("invalid").unwrap_err();
    assert!(!std::format!("{tid_err}").is_empty());
  }

  #[test]
  fn closed_enums_full_trait_and_predicate_coverage() {
    assert_closed_str_enum(&[("buy", Side::Buy), ("sell", Side::Sell)], "long");
    assert!(Side::Buy.is_buy());
    assert!(!Side::Buy.is_sell());
    assert!(Side::Sell.is_sell());
    assert!(!Side::Sell.is_buy());
    assert_eq!(Side::Buy.as_str(), "buy");
    assert_eq!(Side::Sell.as_str(), "sell");

    assert_closed_str_enum(
      &[("mark", TriggerBy::Mark), ("quote", TriggerBy::Quote)],
      "index",
    );
    assert!(TriggerBy::Mark.is_mark());
    assert!(!TriggerBy::Mark.is_quote());
    assert!(TriggerBy::Quote.is_quote());
    assert!(!TriggerBy::Quote.is_mark());
    assert_eq!(TriggerBy::Mark.as_str(), "mark");
    assert_eq!(TriggerBy::Quote.as_str(), "quote");

    assert_closed_str_enum(
      &[
        ("cross", MarginMode::Cross),
        ("isolated", MarginMode::Isolated),
      ],
      "portfolio",
    );
    assert!(MarginMode::Cross.is_cross());
    assert!(!MarginMode::Cross.is_isolated());
    assert!(MarginMode::Isolated.is_isolated());
    assert!(!MarginMode::Isolated.is_cross());
    assert_eq!(MarginMode::Cross.as_str(), "cross");
    assert_eq!(MarginMode::Isolated.as_str(), "isolated");

    assert_closed_str_enum(
      &[
        ("parent", ChildOrderSize::Parent),
        ("position", ChildOrderSize::Position),
      ],
      "all",
    );
    assert!(ChildOrderSize::Parent.is_parent());
    assert!(!ChildOrderSize::Parent.is_position());
    assert!(ChildOrderSize::Position.is_position());
    assert!(!ChildOrderSize::Position.is_parent());
    assert_eq!(ChildOrderSize::Parent.as_str(), "parent");
    assert_eq!(ChildOrderSize::Position.as_str(), "position");

    assert_closed_str_enum(
      &[
        ("perpetual", ContractType::Perpetual),
        ("swap", ContractType::Swap),
      ],
      "future",
    );
    assert!(ContractType::Perpetual.is_perpetual());
    assert!(!ContractType::Perpetual.is_swap());
    assert!(ContractType::Swap.is_swap());
    assert!(!ContractType::Swap.is_perpetual());
    assert_eq!(ContractType::Perpetual.as_str(), "perpetual");
    assert_eq!(ContractType::Swap.as_str(), "swap");
  }

  #[test]
  fn price_precision_negative_bounds_and_trigger_order_size_helpers() {
    assert!(!PricePrecision::new(2, -1, 6).is_valid_price(Decimal::ONE));
    assert!(!PricePrecision::new(2, 4, -1).is_valid_price(Decimal::ONE));
    let p = PricePrecision::new(2, 4, 6);
    assert_eq!(hash_of(&p), hash_of(&PricePrecision::new(2, 4, 6)));

    let mut fixed = TriggerOrderSize::from(Decimal::ONE);
    assert!(fixed.is_fixed());
    assert!(!fixed.is_position());
    assert_eq!(fixed.unwrap_fixed_ref(), &Decimal::ONE);
    *fixed.unwrap_fixed_mut() = Decimal::TEN;
    let mut ten = Decimal::TEN;
    assert_eq!(fixed.try_unwrap_fixed_ref(), Ok(&Decimal::TEN));
    assert_eq!(fixed.try_unwrap_fixed_mut(), Ok(&mut ten));
    assert_eq!(fixed.try_unwrap_fixed(), Ok(Decimal::TEN));
    assert_eq!(fixed.unwrap_fixed(), Decimal::TEN);

    let mut pos = TriggerOrderSize::Position;
    assert!(!pos.is_fixed());
    assert!(pos.is_position());
    assert_eq!(pos.try_unwrap_fixed_ref(), Err(&TriggerOrderSize::Position));
    assert_eq!(
      pos.try_unwrap_fixed_mut(),
      Err(&mut TriggerOrderSize::Position)
    );
    assert_eq!(pos.try_unwrap_fixed(), Err(TriggerOrderSize::Position));
    assert!(fixed < pos);
    assert_eq!(
      hash_of(&pos),
      hash_of(&TriggerOrderSize::from_str("position").unwrap())
    );
    let err = TriggerOrderSize::try_from("invalid").unwrap_err();
    assert!(!std::format!("{err}").is_empty());
  }

  #[test]
  fn parse_client_order_id_error_helpers_and_display() {
    use crate::error::ParseClientOrderIdError;

    let mut empty = ParseClientOrderIdError::Empty;
    assert!(empty.is_empty());
    assert!(!empty.is_too_long());
    assert!(!empty.is_invalid_byte());
    assert_eq!(
      empty.try_unwrap_too_long(),
      Err(ParseClientOrderIdError::Empty)
    );
    assert_eq!(
      empty.try_unwrap_too_long_ref(),
      Err(&ParseClientOrderIdError::Empty)
    );
    assert_eq!(
      empty.try_unwrap_too_long_mut(),
      Err(&mut ParseClientOrderIdError::Empty)
    );
    assert_eq!(
      empty.try_unwrap_invalid_byte(),
      Err(ParseClientOrderIdError::Empty)
    );
    assert_eq!(
      empty.try_unwrap_invalid_byte_ref(),
      Err(&ParseClientOrderIdError::Empty)
    );
    assert_eq!(
      empty.try_unwrap_invalid_byte_mut(),
      Err(&mut ParseClientOrderIdError::Empty)
    );
    assert!(std::format!("{empty}").contains("empty"));

    let mut too_long = ParseClientOrderIdError::TooLong(37);
    assert!(too_long.is_too_long());
    assert_eq!(too_long.unwrap_too_long_ref(), &37);
    *too_long.unwrap_too_long_mut() = 40;
    assert_eq!(too_long.try_unwrap_too_long_ref(), Ok(&40));
    assert_eq!(too_long.try_unwrap_too_long_mut(), Ok(&mut 40));
    assert_eq!(too_long.try_unwrap_too_long(), Ok(40));
    assert_eq!(too_long.unwrap_too_long(), 40);
    assert!(std::format!("{too_long}").contains("40"));

    let mut invalid = ParseClientOrderIdError::InvalidByte(b' ');
    assert!(invalid.is_invalid_byte());
    assert_eq!(invalid.unwrap_invalid_byte_ref(), &b' ');
    *invalid.unwrap_invalid_byte_mut() = b'/';
    assert_eq!(invalid.try_unwrap_invalid_byte_ref(), Ok(&b'/'));
    assert_eq!(invalid.try_unwrap_invalid_byte_mut(), Ok(&mut b'/'));
    assert_eq!(invalid.try_unwrap_invalid_byte(), Ok(b'/'));
    assert_eq!(invalid.unwrap_invalid_byte(), b'/');
    assert!(std::format!("{invalid}").contains("2f"));
    assert_eq!(
      hash_of(&invalid),
      hash_of(&ParseClientOrderIdError::InvalidByte(b'/'))
    );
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

  #[test]
  fn core_serde_error_and_round_trip_paths() {
    assert!(serde_json::from_str::<Decimal>(r#""not-a-decimal""#).is_err());
    assert!(serde_json::from_str::<OrderId>(r#""not-a-uuid""#).is_err());
    assert!(serde_json::from_str::<TradeId>(r#""not-a-uuid""#).is_err());

    for (raw, side) in [(r#""buy""#, Side::Buy), (r#""sell""#, Side::Sell)] {
      assert_eq!(serde_json::from_str::<Side>(raw).unwrap(), side);
      assert_eq!(serde_json::to_string(&side).unwrap(), raw);
    }
    assert!(serde_json::from_str::<Side>(r#""hold""#).is_err());

    for (raw, tb) in [
      (r#""mark""#, TriggerBy::Mark),
      (r#""quote""#, TriggerBy::Quote),
    ] {
      assert_eq!(serde_json::from_str::<TriggerBy>(raw).unwrap(), tb);
      assert_eq!(serde_json::to_string(&tb).unwrap(), raw);
    }
    assert!(serde_json::from_str::<TriggerBy>(r#""last""#).is_err());

    for (raw, mm) in [
      (r#""cross""#, MarginMode::Cross),
      (r#""isolated""#, MarginMode::Isolated),
    ] {
      assert_eq!(serde_json::from_str::<MarginMode>(raw).unwrap(), mm);
      assert_eq!(serde_json::to_string(&mm).unwrap(), raw);
    }
    assert!(serde_json::from_str::<MarginMode>(r#""portfolio""#).is_err());

    for (raw, cs) in [
      (r#""parent""#, ChildOrderSize::Parent),
      (r#""position""#, ChildOrderSize::Position),
    ] {
      assert_eq!(serde_json::from_str::<ChildOrderSize>(raw).unwrap(), cs);
      assert_eq!(serde_json::to_string(&cs).unwrap(), raw);
    }
    assert!(serde_json::from_str::<ChildOrderSize>(r#""half""#).is_err());

    for (raw, ct) in [
      (r#""perpetual""#, ContractType::Perpetual),
      (r#""swap""#, ContractType::Swap),
    ] {
      assert_eq!(serde_json::from_str::<ContractType>(raw).unwrap(), ct);
      assert_eq!(serde_json::to_string(&ct).unwrap(), raw);
    }
    assert!(serde_json::from_str::<ContractType>(r#""dated""#).is_err());

    let p = PricePrecision::new(2, 4, 6);
    let p_json = serde_json::to_string(&p).unwrap();
    assert_eq!(serde_json::from_str::<PricePrecision>(&p_json).unwrap(), p);

    assert!(serde_json::from_str::<TriggerOrderSize>(r#""bad""#).is_err());
    assert!(serde_json::from_str::<TriggerOrderSize>("123").is_err());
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

  fn hash_of<T: core::hash::Hash>(value: &T) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    value.hash(&mut hasher);
    core::hash::Hasher::finish(&hasher)
  }

  fn assert_str_eq(actual: &str, expected: &str) {
    assert_eq!(actual, expected);
  }

  fn assert_string_value<T>(raw_a: &'static str, raw_b: &'static str)
  where
    T: Clone
      + core::fmt::Debug
      + core::fmt::Display
      + Ord
      + core::hash::Hash
      + AsRef<str>
      + core::borrow::Borrow<str>
      + core::ops::Deref<Target = Utf8Bytes>
      + From<&'static str>
      + From<std::string::String>
      + From<Utf8Bytes>
      + Into<Utf8Bytes>
      + FromStr<Err = core::convert::Infallible>
      + PartialEq<str>
      + for<'a> PartialEq<&'a str>,
    str: PartialEq<T>,
    for<'a> &'a str: PartialEq<T>,
  {
    let a = T::from(raw_a);
    let a_owned = T::from(std::string::String::from(raw_a));
    let a_utf8 = T::from(Utf8Bytes::from_static(raw_a));
    let a_parsed = raw_a.parse::<T>().unwrap();
    let b = T::from(raw_b);
    assert_eq!(a, a_owned);
    assert_eq!(a, a_utf8);
    assert_eq!(a, a_parsed);
    assert!(a < b);
    assert_eq!(hash_of(&a), hash_of(&a_owned));
    assert_eq!(std::format!("{a}"), raw_a);
    assert!(!std::format!("{a:?}").is_empty());
    assert_str_eq(a.as_ref(), raw_a);
    assert_str_eq(core::borrow::Borrow::<str>::borrow(&a), raw_a);
    assert_eq!(a.len(), raw_a.len());
    assert!(<T as PartialEq<str>>::eq(&a, raw_a));
    assert!(!<T as PartialEq<str>>::eq(&a, raw_b));
    assert!(<T as PartialEq<&str>>::eq(&a, &raw_a));
    assert!(!<T as PartialEq<&str>>::eq(&a, &raw_b));
    assert!(<str as PartialEq<T>>::eq(raw_a, &a));
    assert!(!<str as PartialEq<T>>::eq(raw_b, &a));
    assert!(<&str as PartialEq<T>>::eq(&raw_a, &a));
    assert!(!<&str as PartialEq<T>>::eq(&raw_b, &a));
    let raw_back: Utf8Bytes = a_owned.into();
    assert_str_eq(raw_back.as_str(), raw_a);
  }

  type OpenEnumCase<T> = (&'static str, T, fn(&T) -> bool);

  fn assert_open_str_enum<T>(known: &[OpenEnumCase<T>], unknown: &'static str)
  where
    T: Clone
      + core::fmt::Debug
      + core::fmt::Display
      + Eq
      + core::hash::Hash
      + AsRef<str>
      + From<&'static str>
      + From<Utf8Bytes>
      + From<std::string::String>
      + FromStr<Err = core::convert::Infallible>
      + PartialEq<str>
      + for<'a> PartialEq<&'a str>,
    str: PartialEq<T>,
    for<'a> &'a str: PartialEq<T>,
  {
    for (idx, (wire, expected, pred)) in known.iter().enumerate() {
      let from_ref = T::from(*wire);
      let from_utf8 = T::from(Utf8Bytes::copy_from_str(wire));
      let from_string = T::from(std::string::String::from(*wire));
      let from_parsed = wire.parse::<T>().unwrap();
      assert_eq!(&from_ref, expected);
      assert_eq!(&from_utf8, expected);
      assert_eq!(&from_string, expected);
      assert_eq!(&from_parsed, expected);
      assert!(pred(expected));
      if let Some((_, other_variant, _)) = known.get((idx + 1) % known.len())
        && known.len() > 1
      {
        assert!(!pred(other_variant));
      }
      assert_str_eq(expected.as_ref(), wire);
      assert_eq!(std::format!("{expected}"), *wire);
      assert!(!std::format!("{expected:?}").is_empty());
      assert_eq!(hash_of(expected), hash_of(&from_ref));
      assert!(<T as PartialEq<str>>::eq(expected, *wire));
      assert!(!<T as PartialEq<str>>::eq(expected, unknown));
      assert!(<T as PartialEq<&str>>::eq(expected, wire));
      assert!(!<T as PartialEq<&str>>::eq(expected, &unknown));
      assert!(<str as PartialEq<T>>::eq(*wire, expected));
      assert!(!<str as PartialEq<T>>::eq(unknown, expected));
      assert!(<&str as PartialEq<T>>::eq(wire, expected));
      assert!(!<&str as PartialEq<T>>::eq(&unknown, expected));
    }

    let u_ref = T::from(unknown);
    let u_utf8 = T::from(Utf8Bytes::copy_from_str(unknown));
    let u_string = T::from(std::string::String::from(unknown));
    let u_parsed = unknown.parse::<T>().unwrap();
    assert_eq!(u_ref, u_utf8);
    assert_eq!(u_ref, u_string);
    assert_eq!(u_ref, u_parsed);
    assert_str_eq(u_ref.as_ref(), unknown);
    assert_eq!(std::format!("{u_ref}"), unknown);
    assert_eq!(hash_of(&u_ref), hash_of(&u_utf8));
    assert!(<T as PartialEq<str>>::eq(&u_ref, unknown));
    assert!(<T as PartialEq<&str>>::eq(&u_ref, &unknown));
    assert!(<str as PartialEq<T>>::eq(unknown, &u_ref));
    assert!(<&str as PartialEq<T>>::eq(&unknown, &u_ref));
  }

  #[test]
  fn try_from_string_for_decimal_and_closed_enums() {
    use crate::{ChildOrderSize, Decimal, MarginMode, Side, TriggerBy, stats::ContractType};

    assert_eq!(
      Decimal::try_from(std::string::String::from("12.34")).unwrap(),
      Decimal::from_str("12.34").unwrap()
    );
    assert!(Decimal::try_from(std::string::String::from("bad")).is_err());

    assert_eq!(
      Side::try_from(std::string::String::from("buy")).unwrap(),
      Side::Buy
    );
    assert!(Side::try_from(std::string::String::from("bad")).is_err());

    assert_eq!(
      TriggerBy::try_from(std::string::String::from("quote")).unwrap(),
      TriggerBy::Quote
    );
    assert!(TriggerBy::try_from(std::string::String::from("bad")).is_err());

    assert_eq!(
      MarginMode::try_from(std::string::String::from("isolated")).unwrap(),
      MarginMode::Isolated
    );
    assert!(MarginMode::try_from(std::string::String::from("bad")).is_err());

    assert_eq!(
      ChildOrderSize::try_from(std::string::String::from("position")).unwrap(),
      ChildOrderSize::Position
    );
    assert!(ChildOrderSize::try_from(std::string::String::from("bad")).is_err());

    assert_eq!(
      ContractType::try_from(std::string::String::from("swap")).unwrap(),
      ContractType::Swap
    );
    assert!(ContractType::try_from(std::string::String::from("bad")).is_err());
  }

  #[test]
  fn string_newtypes_and_client_order_id_full_trait_coverage() {
    use crate::RequestId;

    assert_string_value::<Symbol>("BTC-PERP", "ETH-PERP");
    assert_string_value::<Cursor>("cur_a", "cur_b");
    assert_string_value::<RequestId>("req_a", "req_b");

    assert_eq!(Cursor::from_static("cur_1").as_str(), "cur_1");
    assert_eq!(Cursor::new(Utf8Bytes::from_static("cur_1")), "cur_1");
    assert_eq!(RequestId::from_static("req_1").as_str(), "req_1");
    assert_eq!(RequestId::new(Utf8Bytes::from_static("req_1")), "req_1");

    let cid_a = ClientOrderId::try_from("bot:a-1_0").unwrap();
    let cid_b = ClientOrderId::from_str("bot:b-2_0").unwrap();
    assert_eq!(std::format!("{cid_a}"), "bot:a-1_0");
    assert_eq!(cid_a.as_ref(), "bot:a-1_0");
    assert_eq!(core::borrow::Borrow::<str>::borrow(&cid_a), "bot:a-1_0");
    assert!(<ClientOrderId as PartialEq<str>>::eq(&cid_a, "bot:a-1_0"));
    assert!(!<ClientOrderId as PartialEq<str>>::eq(&cid_a, "bot:b-2_0"));
    assert!(<ClientOrderId as PartialEq<&str>>::eq(&cid_a, &"bot:a-1_0"));
    assert!(cid_a < cid_b);
    assert_eq!(
      hash_of(&cid_a),
      hash_of(&ClientOrderId::new("bot:a-1_0").unwrap())
    );
    assert!(ClientOrderId::try_from("bad id").is_err());
    assert!(ClientOrderId::try_from(Utf8Bytes::from_static("")).is_err());
    assert!(ClientOrderId::try_from(std::string::String::from("bad/id")).is_err());
  }

  #[test]
  fn all_open_string_enums_variants_and_helpers() {
    use crate::{
      fill::TradeType,
      market::{ApiStatus, MarketStatus},
      order::{AccountLimit, OrderStatus, OrderType},
    };

    assert_open_str_enum::<ErrorCode>(
      &[
        ("not_found", ErrorCode::NotFound, ErrorCode::is_not_found),
        (
          "method_not_allowed",
          ErrorCode::MethodNotAllowed,
          ErrorCode::is_method_not_allowed,
        ),
        (
          "request_timeout",
          ErrorCode::RequestTimeout,
          ErrorCode::is_request_timeout,
        ),
        (
          "outcome_unknown",
          ErrorCode::OutcomeUnknown,
          ErrorCode::is_outcome_unknown,
        ),
        (
          "invalid_query",
          ErrorCode::InvalidQuery,
          ErrorCode::is_invalid_query,
        ),
        (
          "invalid_path",
          ErrorCode::InvalidPath,
          ErrorCode::is_invalid_path,
        ),
        (
          "invalid_body",
          ErrorCode::InvalidBody,
          ErrorCode::is_invalid_body,
        ),
        (
          "validation_failed",
          ErrorCode::ValidationFailed,
          ErrorCode::is_validation_failed,
        ),
        (
          "invalid_cursor",
          ErrorCode::InvalidCursor,
          ErrorCode::is_invalid_cursor,
        ),
        (
          "body_too_large",
          ErrorCode::BodyTooLarge,
          ErrorCode::is_body_too_large,
        ),
        (
          "unknown_symbol",
          ErrorCode::UnknownSymbol,
          ErrorCode::is_unknown_symbol,
        ),
        (
          "missing_credentials",
          ErrorCode::MissingCredentials,
          ErrorCode::is_missing_credentials,
        ),
        (
          "malformed_credentials",
          ErrorCode::MalformedCredentials,
          ErrorCode::is_malformed_credentials,
        ),
        (
          "timestamp_out_of_window",
          ErrorCode::TimestampOutOfWindow,
          ErrorCode::is_timestamp_out_of_window,
        ),
        (
          "unknown_key",
          ErrorCode::UnknownKey,
          ErrorCode::is_unknown_key,
        ),
        (
          "invalid_signature",
          ErrorCode::InvalidSignature,
          ErrorCode::is_invalid_signature,
        ),
        (
          "key_revoked",
          ErrorCode::KeyRevoked,
          ErrorCode::is_key_revoked,
        ),
        (
          "key_expired",
          ErrorCode::KeyExpired,
          ErrorCode::is_key_expired,
        ),
        (
          "insufficient_scope",
          ErrorCode::InsufficientScope,
          ErrorCode::is_insufficient_scope,
        ),
        (
          "replayed_request",
          ErrorCode::ReplayedRequest,
          ErrorCode::is_replayed_request,
        ),
        (
          "ip_not_allowed",
          ErrorCode::IpNotAllowed,
          ErrorCode::is_ip_not_allowed,
        ),
        (
          "rate_limited",
          ErrorCode::RateLimited,
          ErrorCode::is_rate_limited,
        ),
        (
          "overloaded",
          ErrorCode::Overloaded,
          ErrorCode::is_overloaded,
        ),
        (
          "account_not_found",
          ErrorCode::AccountNotFound,
          ErrorCode::is_account_not_found,
        ),
        (
          "account_pending",
          ErrorCode::AccountPending,
          ErrorCode::is_account_pending,
        ),
        (
          "invalid_price_increment",
          ErrorCode::InvalidPriceIncrement,
          ErrorCode::is_invalid_price_increment,
        ),
        (
          "market_not_trading",
          ErrorCode::MarketNotTrading,
          ErrorCode::is_market_not_trading,
        ),
        (
          "market_status_unavailable",
          ErrorCode::MarketStatusUnavailable,
          ErrorCode::is_market_status_unavailable,
        ),
        (
          "instrument_not_permitted",
          ErrorCode::InstrumentNotPermitted,
          ErrorCode::is_instrument_not_permitted,
        ),
        (
          "instrument_not_supported",
          ErrorCode::InstrumentNotSupported,
          ErrorCode::is_instrument_not_supported,
        ),
        (
          "reduce_only_required",
          ErrorCode::ReduceOnlyRequired,
          ErrorCode::is_reduce_only_required,
        ),
        (
          "no_position_to_reduce",
          ErrorCode::NoPositionToReduce,
          ErrorCode::is_no_position_to_reduce,
        ),
        (
          "reduce_only_wrong_side",
          ErrorCode::ReduceOnlyWrongSide,
          ErrorCode::is_reduce_only_wrong_side,
        ),
        (
          "reduce_only_exceeds_position",
          ErrorCode::ReduceOnlyExceedsPosition,
          ErrorCode::is_reduce_only_exceeds_position,
        ),
        (
          "invalid_trigger_price",
          ErrorCode::InvalidTriggerPrice,
          ErrorCode::is_invalid_trigger_price,
        ),
        (
          "conflicting_order",
          ErrorCode::ConflictingOrder,
          ErrorCode::is_conflicting_order,
        ),
        (
          "too_many_orders",
          ErrorCode::TooManyOrders,
          ErrorCode::is_too_many_orders,
        ),
        (
          "too_many_resting_orders",
          ErrorCode::TooManyRestingOrders,
          ErrorCode::is_too_many_resting_orders,
        ),
        (
          "below_min_notional",
          ErrorCode::BelowMinNotional,
          ErrorCode::is_below_min_notional,
        ),
        (
          "above_max_notional",
          ErrorCode::AboveMaxNotional,
          ErrorCode::is_above_max_notional,
        ),
        (
          "invalid_size_increment",
          ErrorCode::InvalidSizeIncrement,
          ErrorCode::is_invalid_size_increment,
        ),
        (
          "market_limit_exceeded",
          ErrorCode::MarketLimitExceeded,
          ErrorCode::is_market_limit_exceeded,
        ),
        (
          "risk_check_unavailable",
          ErrorCode::RiskCheckUnavailable,
          ErrorCode::is_risk_check_unavailable,
        ),
        (
          "size_exceeds_liquidity",
          ErrorCode::SizeExceedsLiquidity,
          ErrorCode::is_size_exceeds_liquidity,
        ),
        (
          "quote_unavailable",
          ErrorCode::QuoteUnavailable,
          ErrorCode::is_quote_unavailable,
        ),
        (
          "duplicate_client_order_id",
          ErrorCode::DuplicateClientOrderId,
          ErrorCode::is_duplicate_client_order_id,
        ),
        (
          "order_not_found",
          ErrorCode::OrderNotFound,
          ErrorCode::is_order_not_found,
        ),
        (
          "order_filled",
          ErrorCode::OrderFilled,
          ErrorCode::is_order_filled,
        ),
        (
          "order_rejected",
          ErrorCode::OrderRejected,
          ErrorCode::is_order_rejected,
        ),
        (
          "order_queued",
          ErrorCode::OrderQueued,
          ErrorCode::is_order_queued,
        ),
        (
          "service_unavailable",
          ErrorCode::ServiceUnavailable,
          ErrorCode::is_service_unavailable,
        ),
        (
          "internal_error",
          ErrorCode::InternalError,
          ErrorCode::is_internal_error,
        ),
      ],
      "future_error_code",
    );
    let mut ec_other = ErrorCode::from("custom_ec");
    assert!(ec_other.is_other());
    assert_eq!(ec_other.unwrap_other_ref().as_str(), "custom_ec");
    *ec_other.unwrap_other_mut() = Utf8Bytes::from_static("custom_ec_2");
    assert_eq!(
      ec_other.try_unwrap_other_ref().unwrap().as_str(),
      "custom_ec_2"
    );
    assert_eq!(
      ec_other.try_unwrap_other_mut().unwrap().as_str(),
      "custom_ec_2"
    );
    assert_eq!(
      ec_other.clone().try_unwrap_other().unwrap().as_str(),
      "custom_ec_2"
    );
    assert_eq!(ec_other.unwrap_other().as_str(), "custom_ec_2");
    let mut ec_known = ErrorCode::NotFound;
    assert!(ec_known.try_unwrap_other_ref().is_err());
    assert!(ec_known.try_unwrap_other_mut().is_err());
    assert!(ec_known.try_unwrap_other().is_err());

    assert_open_str_enum::<TradeType>(
      &[
        ("trade", TradeType::Trade, TradeType::is_trade),
        (
          "settlement",
          TradeType::Settlement,
          TradeType::is_settlement,
        ),
        (
          "settlement_market_delisted",
          TradeType::SettlementMarketDelisted,
          TradeType::is_settlement_market_delisted,
        ),
        (
          "liquidation",
          TradeType::Liquidation,
          TradeType::is_liquidation,
        ),
      ],
      "future_trade_type",
    );
    let mut tt_other = TradeType::from("custom_tt");
    assert!(tt_other.is_other());
    assert_eq!(tt_other.unwrap_other_ref().as_str(), "custom_tt");
    *tt_other.unwrap_other_mut() = Utf8Bytes::from_static("custom_tt_2");
    assert_eq!(
      tt_other.try_unwrap_other_ref().unwrap().as_str(),
      "custom_tt_2"
    );
    assert_eq!(
      tt_other.try_unwrap_other_mut().unwrap().as_str(),
      "custom_tt_2"
    );
    assert_eq!(
      tt_other.clone().try_unwrap_other().unwrap().as_str(),
      "custom_tt_2"
    );
    assert_eq!(tt_other.unwrap_other().as_str(), "custom_tt_2");
    let mut tt_known = TradeType::Trade;
    assert!(tt_known.try_unwrap_other_ref().is_err());
    assert!(tt_known.try_unwrap_other_mut().is_err());
    assert!(tt_known.try_unwrap_other().is_err());

    assert_open_str_enum::<ApiStatus>(
      &[
        ("ok", ApiStatus::Ok, ApiStatus::is_ok),
        (
          "cancel_only",
          ApiStatus::CancelOnly,
          ApiStatus::is_cancel_only,
        ),
        (
          "maintenance",
          ApiStatus::Maintenance,
          ApiStatus::is_maintenance,
        ),
      ],
      "future_api_status",
    );
    let mut as_other = ApiStatus::from("custom_as");
    assert!(as_other.is_other());
    assert_eq!(as_other.unwrap_other_ref().as_str(), "custom_as");
    *as_other.unwrap_other_mut() = Utf8Bytes::from_static("custom_as_2");
    assert_eq!(
      as_other.try_unwrap_other_ref().unwrap().as_str(),
      "custom_as_2"
    );
    assert_eq!(
      as_other.try_unwrap_other_mut().unwrap().as_str(),
      "custom_as_2"
    );
    assert_eq!(
      as_other.clone().try_unwrap_other().unwrap().as_str(),
      "custom_as_2"
    );
    assert_eq!(as_other.unwrap_other().as_str(), "custom_as_2");
    let mut as_known = ApiStatus::Ok;
    assert!(as_known.try_unwrap_other_ref().is_err());
    assert!(as_known.try_unwrap_other_mut().is_err());
    assert!(as_known.try_unwrap_other().is_err());

    assert_open_str_enum::<MarketStatus>(
      &[
        ("open", MarketStatus::Open, MarketStatus::is_open),
        ("closed", MarketStatus::Closed, MarketStatus::is_closed),
        ("halted", MarketStatus::Halted, MarketStatus::is_halted),
      ],
      "future_market_status",
    );
    let mut ms_other = MarketStatus::from("custom_ms");
    assert!(ms_other.is_other());
    assert_eq!(ms_other.unwrap_other_ref().as_str(), "custom_ms");
    *ms_other.unwrap_other_mut() = Utf8Bytes::from_static("custom_ms_2");
    assert_eq!(
      ms_other.try_unwrap_other_ref().unwrap().as_str(),
      "custom_ms_2"
    );
    assert_eq!(
      ms_other.try_unwrap_other_mut().unwrap().as_str(),
      "custom_ms_2"
    );
    assert_eq!(
      ms_other.clone().try_unwrap_other().unwrap().as_str(),
      "custom_ms_2"
    );
    assert_eq!(ms_other.unwrap_other().as_str(), "custom_ms_2");
    let mut ms_known = MarketStatus::Open;
    assert!(ms_known.try_unwrap_other_ref().is_err());
    assert!(ms_known.try_unwrap_other_mut().is_err());
    assert!(ms_known.try_unwrap_other().is_err());

    assert_open_str_enum::<OrderType>(
      &[
        ("market", OrderType::Market, OrderType::is_market),
        ("limit", OrderType::Limit, OrderType::is_limit),
        (
          "take_profit",
          OrderType::TakeProfit,
          OrderType::is_take_profit,
        ),
        ("stop_loss", OrderType::StopLoss, OrderType::is_stop_loss),
        ("stop_limit", OrderType::StopLimit, OrderType::is_stop_limit),
      ],
      "future_order_type",
    );
    let mut ot_other = OrderType::from("custom_ot");
    assert!(ot_other.is_other());
    assert_eq!(ot_other.unwrap_other_ref().as_str(), "custom_ot");
    *ot_other.unwrap_other_mut() = Utf8Bytes::from_static("custom_ot_2");
    assert_eq!(
      ot_other.try_unwrap_other_ref().unwrap().as_str(),
      "custom_ot_2"
    );
    assert_eq!(
      ot_other.try_unwrap_other_mut().unwrap().as_str(),
      "custom_ot_2"
    );
    assert_eq!(
      ot_other.clone().try_unwrap_other().unwrap().as_str(),
      "custom_ot_2"
    );
    assert_eq!(ot_other.unwrap_other().as_str(), "custom_ot_2");
    let mut ot_known = OrderType::Market;
    assert!(ot_known.try_unwrap_other_ref().is_err());
    assert!(ot_known.try_unwrap_other_mut().is_err());
    assert!(ot_known.try_unwrap_other().is_err());

    assert_open_str_enum::<OrderStatus>(
      &[
        ("queued", OrderStatus::Queued, OrderStatus::is_queued),
        ("open", OrderStatus::Open, OrderStatus::is_open),
        (
          "untriggered",
          OrderStatus::Untriggered,
          OrderStatus::is_untriggered,
        ),
        ("filled", OrderStatus::Filled, OrderStatus::is_filled),
        ("rejected", OrderStatus::Rejected, OrderStatus::is_rejected),
        ("canceled", OrderStatus::Canceled, OrderStatus::is_canceled),
      ],
      "future_order_status",
    );
    for active in [
      OrderStatus::Queued,
      OrderStatus::Open,
      OrderStatus::Untriggered,
    ] {
      assert!(active.is_active());
      assert!(!active.is_terminal());
    }
    for terminal in [
      OrderStatus::Filled,
      OrderStatus::Rejected,
      OrderStatus::Canceled,
    ] {
      assert!(!terminal.is_active());
      assert!(terminal.is_terminal());
    }
    let mut os_other = OrderStatus::from("custom_os");
    assert!(!os_other.is_active());
    assert!(!os_other.is_terminal());
    assert!(os_other.is_other());
    assert_eq!(os_other.unwrap_other_ref().as_str(), "custom_os");
    *os_other.unwrap_other_mut() = Utf8Bytes::from_static("custom_os_2");
    assert_eq!(
      os_other.try_unwrap_other_ref().unwrap().as_str(),
      "custom_os_2"
    );
    assert_eq!(
      os_other.try_unwrap_other_mut().unwrap().as_str(),
      "custom_os_2"
    );
    assert_eq!(
      os_other.clone().try_unwrap_other().unwrap().as_str(),
      "custom_os_2"
    );
    assert_eq!(os_other.unwrap_other().as_str(), "custom_os_2");
    let mut os_known = OrderStatus::Open;
    assert!(os_known.try_unwrap_other_ref().is_err());
    assert!(os_known.try_unwrap_other_mut().is_err());
    assert!(os_known.try_unwrap_other().is_err());

    assert_open_str_enum::<AccountLimit>(
      &[
        (
          "gross_notional",
          AccountLimit::GrossNotional,
          AccountLimit::is_gross_notional,
        ),
        (
          "net_notional",
          AccountLimit::NetNotional,
          AccountLimit::is_net_notional,
        ),
        (
          "market_notional",
          AccountLimit::MarketNotional,
          AccountLimit::is_market_notional,
        ),
        (
          "leverage_tier_notional",
          AccountLimit::LeverageTierNotional,
          AccountLimit::is_leverage_tier_notional,
        ),
      ],
      "future_limit",
    );
    let mut al_other = AccountLimit::from("custom_al");
    assert!(al_other.is_other());
    assert_eq!(al_other.unwrap_other_ref().as_str(), "custom_al");
    *al_other.unwrap_other_mut() = Utf8Bytes::from_static("custom_al_2");
    assert_eq!(
      al_other.try_unwrap_other_ref().unwrap().as_str(),
      "custom_al_2"
    );
    assert_eq!(
      al_other.try_unwrap_other_mut().unwrap().as_str(),
      "custom_al_2"
    );
    assert_eq!(
      al_other.clone().try_unwrap_other().unwrap().as_str(),
      "custom_al_2"
    );
    assert_eq!(al_other.unwrap_other().as_str(), "custom_al_2");
    let mut al_known = AccountLimit::GrossNotional;
    assert!(al_known.try_unwrap_other_ref().is_err());
    assert!(al_known.try_unwrap_other_mut().is_err());
    assert!(al_known.try_unwrap_other().is_err());

    assert_open_str_enum::<RejectReason>(
      &[
        (
          "slippage_exceeded",
          RejectReason::SlippageExceeded,
          RejectReason::is_slippage_exceeded,
        ),
        (
          "insufficient_margin",
          RejectReason::InsufficientMargin,
          RejectReason::is_insufficient_margin,
        ),
        (
          "reduce_only_violated",
          RejectReason::ReduceOnlyViolated,
          RejectReason::is_reduce_only_violated,
        ),
        (
          "invalid_order",
          RejectReason::InvalidOrder,
          RejectReason::is_invalid_order,
        ),
        (
          "quote_unavailable",
          RejectReason::QuoteUnavailable,
          RejectReason::is_quote_unavailable,
        ),
        (
          "settlement_failed",
          RejectReason::SettlementFailed,
          RejectReason::is_settlement_failed,
        ),
        (
          "account_limit_exceeded",
          RejectReason::AccountLimitExceeded,
          RejectReason::is_account_limit_exceeded,
        ),
        (
          "leverage_limit_exceeded",
          RejectReason::LeverageLimitExceeded,
          RejectReason::is_leverage_limit_exceeded,
        ),
        (
          "market_limit_exceeded",
          RejectReason::MarketLimitExceeded,
          RejectReason::is_market_limit_exceeded,
        ),
        (
          "price_check_failed",
          RejectReason::PriceCheckFailed,
          RejectReason::is_price_check_failed,
        ),
        (
          "trading_disabled",
          RejectReason::TradingDisabled,
          RejectReason::is_trading_disabled,
        ),
        (
          "market_not_trading",
          RejectReason::MarketNotTrading,
          RejectReason::is_market_not_trading,
        ),
        (
          "internal_error",
          RejectReason::InternalError,
          RejectReason::is_internal_error,
        ),
      ],
      "future_reject_reason",
    );
    let mut rr_other = RejectReason::from("custom_rr");
    assert!(rr_other.is_other());
    assert_eq!(rr_other.unwrap_other_ref().as_str(), "custom_rr");
    *rr_other.unwrap_other_mut() = Utf8Bytes::from_static("custom_rr_2");
    assert_eq!(
      rr_other.try_unwrap_other_ref().unwrap().as_str(),
      "custom_rr_2"
    );
    assert_eq!(
      rr_other.try_unwrap_other_mut().unwrap().as_str(),
      "custom_rr_2"
    );
    assert_eq!(
      rr_other.clone().try_unwrap_other().unwrap().as_str(),
      "custom_rr_2"
    );
    assert_eq!(rr_other.unwrap_other().as_str(), "custom_rr_2");
    let mut rr_known = RejectReason::InvalidOrder;
    assert!(rr_known.try_unwrap_other_ref().is_err());
    assert!(rr_known.try_unwrap_other_mut().is_err());
    assert!(rr_known.try_unwrap_other().is_err());

    assert_open_str_enum::<CancelReason>(
      &[
        (
          "user_canceled",
          CancelReason::UserCanceled,
          CancelReason::is_user_canceled,
        ),
        (
          "parent_canceled",
          CancelReason::ParentCanceled,
          CancelReason::is_parent_canceled,
        ),
        (
          "parent_rejected",
          CancelReason::ParentRejected,
          CancelReason::is_parent_rejected,
        ),
        (
          "no_position_to_reduce",
          CancelReason::NoPositionToReduce,
          CancelReason::is_no_position_to_reduce,
        ),
        (
          "reduce_only_wrong_side",
          CancelReason::ReduceOnlyWrongSide,
          CancelReason::is_reduce_only_wrong_side,
        ),
        (
          "reduce_only_exceeds_position",
          CancelReason::ReduceOnlyExceedsPosition,
          CancelReason::is_reduce_only_exceeds_position,
        ),
        (
          "market_delisted",
          CancelReason::MarketDelisted,
          CancelReason::is_market_delisted,
        ),
        (
          "system_canceled",
          CancelReason::SystemCanceled,
          CancelReason::is_system_canceled,
        ),
      ],
      "future_cancel_reason",
    );
    let mut cr_other = CancelReason::from("custom_cr");
    assert!(cr_other.is_other());
    assert_eq!(cr_other.unwrap_other_ref().as_str(), "custom_cr");
    *cr_other.unwrap_other_mut() = Utf8Bytes::from_static("custom_cr_2");
    assert_eq!(
      cr_other.try_unwrap_other_ref().unwrap().as_str(),
      "custom_cr_2"
    );
    assert_eq!(
      cr_other.try_unwrap_other_mut().unwrap().as_str(),
      "custom_cr_2"
    );
    assert_eq!(
      cr_other.clone().try_unwrap_other().unwrap().as_str(),
      "custom_cr_2"
    );
    assert_eq!(cr_other.unwrap_other().as_str(), "custom_cr_2");
    let mut cr_known = CancelReason::UserCanceled;
    assert!(cr_known.try_unwrap_other_ref().is_err());
    assert!(cr_known.try_unwrap_other_mut().is_err());
    assert!(cr_known.try_unwrap_other().is_err());

    assert_open_str_enum::<OrderReason>(
      &[
        (
          "slippage_exceeded",
          OrderReason::Reject(RejectReason::SlippageExceeded),
          OrderReason::is_reject,
        ),
        (
          "user_canceled",
          OrderReason::Cancel(CancelReason::UserCanceled),
          OrderReason::is_cancel,
        ),
      ],
      "future_order_reason",
    );
    let mut or_rej = OrderReason::Reject(RejectReason::InvalidOrder);
    assert!(or_rej.is_reject());
    assert!(!or_rej.is_cancel());
    assert!(!or_rej.is_other());
    assert_eq!(or_rej.unwrap_reject_ref(), &RejectReason::InvalidOrder);
    *or_rej.unwrap_reject_mut() = RejectReason::InternalError;
    assert_eq!(
      or_rej.try_unwrap_reject_ref(),
      Ok(&RejectReason::InternalError)
    );
    assert_eq!(
      or_rej.try_unwrap_reject_mut(),
      Ok(&mut RejectReason::InternalError)
    );
    assert!(or_rej.try_unwrap_cancel_ref().is_err());
    assert!(or_rej.try_unwrap_cancel_mut().is_err());
    assert!(or_rej.clone().try_unwrap_cancel().is_err());
    assert!(or_rej.try_unwrap_other_ref().is_err());
    assert!(or_rej.try_unwrap_other_mut().is_err());
    assert!(or_rej.clone().try_unwrap_other().is_err());
    assert_eq!(
      or_rej.clone().try_unwrap_reject(),
      Ok(RejectReason::InternalError)
    );
    assert_eq!(or_rej.unwrap_reject(), RejectReason::InternalError);

    let mut or_can = OrderReason::Cancel(CancelReason::UserCanceled);
    assert!(or_can.is_cancel());
    assert_eq!(or_can.unwrap_cancel_ref(), &CancelReason::UserCanceled);
    *or_can.unwrap_cancel_mut() = CancelReason::SystemCanceled;
    assert_eq!(
      or_can.try_unwrap_cancel_ref(),
      Ok(&CancelReason::SystemCanceled)
    );
    assert_eq!(
      or_can.try_unwrap_cancel_mut(),
      Ok(&mut CancelReason::SystemCanceled)
    );
    assert!(or_can.try_unwrap_reject_ref().is_err());
    assert!(or_can.try_unwrap_reject_mut().is_err());
    assert!(or_can.clone().try_unwrap_reject().is_err());
    assert_eq!(
      or_can.clone().try_unwrap_cancel(),
      Ok(CancelReason::SystemCanceled)
    );
    assert_eq!(or_can.unwrap_cancel(), CancelReason::SystemCanceled);

    let mut or_other = OrderReason::from("custom_or");
    assert!(or_other.is_other());
    assert_eq!(or_other.unwrap_other_ref().as_str(), "custom_or");
    *or_other.unwrap_other_mut() = Utf8Bytes::from_static("custom_or_2");
    assert_eq!(
      or_other.try_unwrap_other_ref().unwrap().as_str(),
      "custom_or_2"
    );
    assert_eq!(
      or_other.try_unwrap_other_mut().unwrap().as_str(),
      "custom_or_2"
    );
    assert_eq!(
      or_other.clone().try_unwrap_other().unwrap().as_str(),
      "custom_or_2"
    );
    assert_eq!(or_other.unwrap_other().as_str(), "custom_or_2");
  }

  #[test]
  fn order_builders_getters_and_selectors_full_coverage() {
    use crate::{
      ChildOrderSize, Decimal, Side, TriggerBy,
      order::{
        ChildOrderBody, PlaceLimitOrder, PlaceMarketOrder, PlaceOrderBody, PlaceStopLossOrder,
        PlaceTakeProfitOrder, TriggerOrderSize,
      },
    };

    let cid = ClientOrderId::new("ord:full-1").unwrap();
    let tp_child = ChildOrderBody::new(
      Decimal::from(110_000u32),
      TriggerBy::Mark,
      Some(Decimal::from_str("0.02").unwrap()),
    )
    .with_size(ChildOrderSize::Position);
    assert_eq!(tp_child.trigger_price(), Decimal::from(110_000u32));
    assert_eq!(tp_child.trigger_by(), TriggerBy::Mark);
    assert_eq!(
      tp_child.max_slippage(),
      Some(Decimal::from_str("0.02").unwrap())
    );
    assert_eq!(tp_child.size(), Some(ChildOrderSize::Position));

    let sl_child = ChildOrderBody::new(Decimal::from(80_000u32), TriggerBy::Quote, None);
    assert_eq!(sl_child.size(), None);

    let market = PlaceMarketOrder::new(
      "BTC-PERP",
      Side::Buy,
      Decimal::from_str("0.5").unwrap(),
      Decimal::from_str("0.01").unwrap(),
    )
    .with_reduce_only(true)
    .with_client_order_id(cid.clone())
    .with_take_profit(tp_child)
    .with_stop_loss(sl_child);
    assert_eq!(market.symbol(), "BTC-PERP");
    assert_eq!(market.side(), Side::Buy);
    assert_eq!(market.size(), Decimal::from_str("0.5").unwrap());
    assert_eq!(market.max_slippage(), Decimal::from_str("0.01").unwrap());
    assert_eq!(market.reduce_only(), Some(true));
    assert_eq!(market.client_order_id(), Some(&cid));
    assert_eq!(market.take_profit(), Some(&tp_child));
    assert_eq!(market.stop_loss(), Some(&sl_child));

    let limit = PlaceLimitOrder::new(
      "ETH-PERP",
      Side::Sell,
      Decimal::from(2u32),
      Decimal::from(3_500u32),
      TriggerBy::Quote,
      None,
    )
    .with_reduce_only(false)
    .with_client_order_id(cid.clone())
    .with_take_profit(tp_child)
    .with_stop_loss(sl_child);
    assert_eq!(limit.symbol(), "ETH-PERP");
    assert_eq!(limit.side(), Side::Sell);
    assert_eq!(limit.size(), Decimal::from(2u32));
    assert_eq!(limit.price(), Decimal::from(3_500u32));
    assert_eq!(limit.trigger_by(), TriggerBy::Quote);
    assert_eq!(limit.max_slippage(), None);
    assert_eq!(limit.reduce_only(), Some(false));
    assert_eq!(limit.client_order_id(), Some(&cid));
    assert_eq!(limit.take_profit(), Some(&tp_child));
    assert_eq!(limit.stop_loss(), Some(&sl_child));

    let tp = PlaceTakeProfitOrder::new(
      "BTC-PERP",
      Side::Sell,
      TriggerOrderSize::Position,
      Decimal::from(120_000u32),
      TriggerBy::Mark,
      None,
    )
    .with_client_order_id(cid.clone());
    assert_eq!(tp.symbol(), "BTC-PERP");
    assert_eq!(tp.side(), Side::Sell);
    assert_eq!(tp.size(), TriggerOrderSize::Position);
    assert_eq!(tp.trigger_price(), Decimal::from(120_000u32));
    assert_eq!(tp.trigger_by(), TriggerBy::Mark);
    assert_eq!(tp.max_slippage(), None);
    assert_eq!(tp.client_order_id(), Some(&cid));

    let sl = PlaceStopLossOrder::new(
      "BTC-PERP",
      Side::Sell,
      Decimal::from_str("0.5").unwrap(),
      Decimal::from(80_000u32),
      TriggerBy::Quote,
      Some(Decimal::from_str("0.03").unwrap()),
    )
    .with_client_order_id(cid.clone());
    assert_eq!(sl.symbol(), "BTC-PERP");
    assert_eq!(sl.side(), Side::Sell);
    assert_eq!(
      sl.size(),
      TriggerOrderSize::Fixed(Decimal::from_str("0.5").unwrap())
    );
    assert_eq!(sl.trigger_price(), Decimal::from(80_000u32));
    assert_eq!(sl.trigger_by(), TriggerBy::Quote);
    assert_eq!(sl.max_slippage(), Some(Decimal::from_str("0.03").unwrap()));
    assert_eq!(sl.client_order_id(), Some(&cid));

    let mut b_mkt = PlaceOrderBody::from(market.clone());
    assert!(b_mkt.is_market());
    assert!(!b_mkt.is_limit());
    assert!(!b_mkt.is_take_profit());
    assert!(!b_mkt.is_stop_loss());
    assert_eq!(b_mkt.unwrap_market_ref(), &market);
    assert_eq!(b_mkt.unwrap_market_mut(), &mut market.clone());
    assert_eq!(b_mkt.try_unwrap_market_ref(), Ok(&market));
    assert_eq!(b_mkt.try_unwrap_market_mut(), Ok(&mut market.clone()));
    assert!(b_mkt.try_unwrap_limit_ref().is_err());
    assert!(b_mkt.try_unwrap_limit_mut().is_err());
    assert!(b_mkt.clone().try_unwrap_limit().is_err());
    assert!(b_mkt.try_unwrap_take_profit_ref().is_err());
    assert!(b_mkt.try_unwrap_take_profit_mut().is_err());
    assert!(b_mkt.clone().try_unwrap_take_profit().is_err());
    assert!(b_mkt.try_unwrap_stop_loss_ref().is_err());
    assert!(b_mkt.try_unwrap_stop_loss_mut().is_err());
    assert!(b_mkt.clone().try_unwrap_stop_loss().is_err());
    assert_eq!(b_mkt.clone().try_unwrap_market(), Ok(market.clone()));
    assert_eq!(b_mkt.unwrap_market(), market);

    let mut b_lim = PlaceOrderBody::from(limit.clone());
    assert!(b_lim.is_limit());
    assert_eq!(b_lim.unwrap_limit_ref(), &limit);
    assert_eq!(b_lim.unwrap_limit_mut(), &mut limit.clone());
    assert_eq!(b_lim.try_unwrap_limit_ref(), Ok(&limit));
    assert_eq!(b_lim.try_unwrap_limit_mut(), Ok(&mut limit.clone()));
    assert!(b_lim.try_unwrap_market_ref().is_err());
    assert!(b_lim.try_unwrap_market_mut().is_err());
    assert!(b_lim.clone().try_unwrap_market().is_err());
    assert_eq!(b_lim.clone().try_unwrap_limit(), Ok(limit.clone()));
    assert_eq!(b_lim.unwrap_limit(), limit);

    let mut b_tp = PlaceOrderBody::from(tp.clone());
    assert!(b_tp.is_take_profit());
    assert_eq!(b_tp.unwrap_take_profit_ref(), &tp);
    assert_eq!(b_tp.unwrap_take_profit_mut(), &mut tp.clone());
    assert_eq!(b_tp.try_unwrap_take_profit_ref(), Ok(&tp));
    assert_eq!(b_tp.try_unwrap_take_profit_mut(), Ok(&mut tp.clone()));
    assert_eq!(b_tp.clone().try_unwrap_take_profit(), Ok(tp.clone()));
    assert_eq!(b_tp.unwrap_take_profit(), tp);

    let mut b_sl = PlaceOrderBody::from(sl.clone());
    assert!(b_sl.is_stop_loss());
    assert_eq!(b_sl.unwrap_stop_loss_ref(), &sl);
    assert_eq!(b_sl.unwrap_stop_loss_mut(), &mut sl.clone());
    assert_eq!(b_sl.try_unwrap_stop_loss_ref(), Ok(&sl));
    assert_eq!(b_sl.try_unwrap_stop_loss_mut(), Ok(&mut sl.clone()));
    assert_eq!(b_sl.clone().try_unwrap_stop_loss(), Ok(sl.clone()));
    assert_eq!(b_sl.unwrap_stop_loss(), sl);

    let mut lq_all = ListOrdersQuery::All;
    assert!(lq_all.is_all());
    assert!(!lq_all.is_symbol());
    assert!(!lq_all.is_client_order_id());
    assert!(lq_all.try_unwrap_symbol_ref().is_err());
    assert!(lq_all.try_unwrap_symbol_mut().is_err());
    assert!(lq_all.clone().try_unwrap_symbol().is_err());
    assert!(lq_all.try_unwrap_client_order_id_ref().is_err());
    assert!(lq_all.try_unwrap_client_order_id_mut().is_err());
    assert!(lq_all.try_unwrap_client_order_id().is_err());

    let mut lq_sym = ListOrdersQuery::from(Symbol::from("BTC-PERP"));
    assert!(lq_sym.is_symbol());
    *lq_sym.unwrap_symbol_mut() = Symbol::from("SOL-PERP");
    assert_eq!(lq_sym.try_unwrap_symbol_ref().unwrap(), "SOL-PERP");
    assert_eq!(lq_sym.try_unwrap_symbol_mut().unwrap().as_str(), "SOL-PERP");
    assert_eq!(lq_sym.clone().try_unwrap_symbol().unwrap(), "SOL-PERP");
    assert_eq!(lq_sym.unwrap_symbol(), "SOL-PERP");

    let mut lq_cid = ListOrdersQuery::from(cid.clone());
    assert!(lq_cid.is_client_order_id());
    let cid2 = ClientOrderId::new("ord:full-2").unwrap();
    *lq_cid.unwrap_client_order_id_mut() = cid2.clone();
    assert_eq!(lq_cid.try_unwrap_client_order_id_ref(), Ok(&cid2));
    assert_eq!(
      lq_cid.try_unwrap_client_order_id_mut(),
      Ok(&mut cid2.clone())
    );
    assert_eq!(
      lq_cid.clone().try_unwrap_client_order_id(),
      Ok(cid2.clone())
    );
    assert_eq!(lq_cid.unwrap_client_order_id(), cid2);

    let oid = OrderId::from_str("550e8400-e29b-41d4-a716-446655440000").unwrap();
    let mut expected_oid = oid;
    let mut cot_oid = CancelOrderTarget::from(oid);
    assert!(cot_oid.is_order_id());
    assert!(!cot_oid.is_client_order_id());
    assert_eq!(cot_oid.unwrap_order_id_ref(), &oid);
    assert_eq!(cot_oid.unwrap_order_id_mut(), &mut expected_oid);
    assert_eq!(cot_oid.try_unwrap_order_id_ref(), Ok(&oid));
    assert_eq!(cot_oid.try_unwrap_order_id_mut(), Ok(&mut expected_oid));
    assert!(cot_oid.try_unwrap_client_order_id_ref().is_err());
    assert!(cot_oid.try_unwrap_client_order_id_mut().is_err());
    assert!(cot_oid.clone().try_unwrap_client_order_id().is_err());
    assert_eq!(cot_oid.clone().try_unwrap_order_id(), Ok(oid));
    assert_eq!(cot_oid.unwrap_order_id(), oid);

    let mut cot_cid = CancelOrderTarget::from(cid.clone());
    assert!(cot_cid.is_client_order_id());
    assert_eq!(cot_cid.unwrap_client_order_id_ref(), &cid);
    assert_eq!(cot_cid.unwrap_client_order_id_mut(), &mut cid.clone());
    assert_eq!(cot_cid.try_unwrap_client_order_id_ref(), Ok(&cid));
    assert_eq!(
      cot_cid.try_unwrap_client_order_id_mut(),
      Ok(&mut cid.clone())
    );
    assert!(cot_cid.try_unwrap_order_id_ref().is_err());
    assert!(cot_cid.try_unwrap_order_id_mut().is_err());
    assert!(cot_cid.clone().try_unwrap_order_id().is_err());
    assert_eq!(
      cot_cid.clone().try_unwrap_client_order_id(),
      Ok(cid.clone())
    );
    assert_eq!(cot_cid.unwrap_client_order_id(), cid);

    let mut cots_all = CancelOrdersTarget::All;
    assert!(cots_all.is_all());
    assert!(!cots_all.is_symbol());
    assert!(cots_all.try_unwrap_symbol_ref().is_err());
    assert!(cots_all.try_unwrap_symbol_mut().is_err());
    assert!(cots_all.try_unwrap_symbol().is_err());

    let mut cots_sym = CancelOrdersTarget::from(Symbol::from("ETH-PERP"));
    assert!(cots_sym.is_symbol());
    *cots_sym.unwrap_symbol_mut() = Symbol::from("ARB-PERP");
    assert_eq!(cots_sym.try_unwrap_symbol_ref().unwrap(), "ARB-PERP");
    assert_eq!(
      cots_sym.try_unwrap_symbol_mut().unwrap().as_str(),
      "ARB-PERP"
    );
    assert_eq!(cots_sym.clone().try_unwrap_symbol().unwrap(), "ARB-PERP");
    assert_eq!(cots_sym.unwrap_symbol(), "ARB-PERP");

    let empty_q = HistoryQuery::new();
    assert_eq!(empty_q, HistoryQuery::default());
    assert!(empty_q.symbol().is_none());
    assert!(empty_q.start().is_none());
    assert!(empty_q.end().is_none());
    assert!(empty_q.limit().is_none());
    assert!(empty_q.cursor().is_none());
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

  fn assert_open_enum_serde<T>(known_str: &str, expected: &T, unknown_str: &str)
  where
    T: core::fmt::Debug + PartialEq + AsRef<str> + serde::Serialize + serde::de::DeserializeOwned,
  {
    let quoted_known = std::format!("\"{known_str}\"");
    assert_eq!(serde_json::to_string(expected).unwrap(), quoted_known);
    assert_eq!(&serde_json::from_str::<T>(&quoted_known).unwrap(), expected);
    assert_eq!(
      &serde_json::from_value::<T>(serde_json::Value::String(std::string::String::from(
        known_str
      )))
      .unwrap(),
      expected
    );

    // Non-string inputs exercise Visitor::expecting.
    assert!(serde_json::from_str::<T>("123").is_err());
    assert!(serde_json::from_value::<T>(serde_json::Value::Bool(true)).is_err());

    let quoted_unknown = std::format!("\"{unknown_str}\"");
    let res_str = serde_json::from_str::<T>(&quoted_unknown);
    let res_string = serde_json::from_value::<T>(serde_json::Value::String(
      std::string::String::from(unknown_str),
    ));
    #[cfg(feature = "strict-serde")]
    {
      assert!(res_str.is_err());
      assert!(res_string.is_err());
    }
    #[cfg(not(feature = "strict-serde"))]
    {
      assert_eq!(res_str.unwrap().as_ref(), unknown_str);
      assert_eq!(res_string.unwrap().as_ref(), unknown_str);
    }
  }

  #[test]
  fn all_open_enums_and_client_order_id_serde_visitors() {
    use crate::order::OrderReason;

    assert_open_enum_serde("rate_limited", &ErrorCode::RateLimited, "future_err");
    assert_open_enum_serde("settlement", &TradeType::Settlement, "future_trade");
    assert_open_enum_serde("cancel_only", &ApiStatus::CancelOnly, "future_api");
    assert_open_enum_serde("halted", &MarketStatus::Halted, "future_mkt");
    assert_open_enum_serde("take_profit", &OrderType::TakeProfit, "future_type");
    assert_open_enum_serde("untriggered", &OrderStatus::Untriggered, "future_status");
    assert_open_enum_serde("net_notional", &AccountLimit::NetNotional, "future_lim");
    assert_open_enum_serde(
      "price_check_failed",
      &RejectReason::PriceCheckFailed,
      "future_rej",
    );
    assert_open_enum_serde(
      "market_delisted",
      &CancelReason::MarketDelisted,
      "future_can",
    );
    assert_open_enum_serde(
      "user_canceled",
      &OrderReason::Cancel(CancelReason::UserCanceled),
      "future_reason",
    );

    let cid_str: ClientOrderId = serde_json::from_str(r#""bot:from_str""#).unwrap();
    assert_eq!(cid_str, "bot:from_str");
    assert_eq!(
      serde_json::to_string(&cid_str).unwrap(),
      r#""bot:from_str""#
    );
    assert!(serde_json::from_str::<ClientOrderId>(r#""bad id""#).is_err());
    assert!(serde_json::from_str::<ClientOrderId>("123").is_err());

    let cid_owned: ClientOrderId = serde_json::from_value(serde_json::Value::String(
      std::string::String::from("bot:from_string"),
    ))
    .unwrap();
    assert_eq!(cid_owned, "bot:from_string");
    assert!(
      serde_json::from_value::<ClientOrderId>(serde_json::Value::String(
        std::string::String::from("")
      ))
      .is_err()
    );
  }

  #[test]
  fn complete_model_getters_and_serde_round_trips() {
    use crate::{
      Cursor, RequestId, Symbol,
      stats::{ListingFunding, SwapFunding},
    };

    // String newtypes serde round-trip.
    let sym = Symbol::from_static("BTC-PERP");
    assert_eq!(
      serde_json::from_str::<Symbol>(&serde_json::to_string(&sym).unwrap()).unwrap(),
      sym
    );
    let cur = Cursor::from_static("cur_1");
    assert_eq!(
      serde_json::from_str::<Cursor>(&serde_json::to_string(&cur).unwrap()).unwrap(),
      cur
    );
    let req_id = RequestId::from_static("req_1");
    assert_eq!(
      serde_json::from_str::<RequestId>(&serde_json::to_string(&req_id).unwrap()).unwrap(),
      req_id
    );

    // Status round-trip.
    let status: Status = serde_json::from_str(r#"{"status":"maintenance"}"#).unwrap();
    assert_eq!(status.status(), &ApiStatus::Maintenance);
    assert_eq!(
      serde_json::from_str::<Status>(&serde_json::to_string(&status).unwrap()).unwrap(),
      status
    );

    // Instrument getters & round-trip.
    let instruments: Page<Instrument> = serde_json::from_str(
      r#"{
        "results": [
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
            "margin_modes": ["cross", "isolated"],
            "status": "halted",
            "size_step": "0.01",
            "next_open_at": 1796700000000,
            "next_close_at": 1796780000000,
            "scheduled_delist_at": 1800000000000
          }
        ]
      }"#,
    )
    .unwrap();
    let inst = &instruments.results()[0];
    assert_eq!(inst.symbol(), "XAU-SWAP");
    assert_eq!(inst.underlying(), "XAU");
    assert_eq!(inst.settlement_asset(), "USDC");
    assert_eq!(inst.contract_multiplier(), 1);
    assert_eq!(inst.price_precision().min_decimal_figures(), 2);
    assert_eq!(inst.min_notional(), Decimal::TEN);
    assert!(inst.close_only());
    assert_eq!(
      inst.margin_modes(),
      &[MarginMode::Cross, MarginMode::Isolated]
    );
    assert_eq!(inst.status(), Some(&MarketStatus::Halted));
    assert_eq!(inst.size_step(), Some(Decimal::from_str("0.01").unwrap()));
    assert_eq!(
      inst.next_open_at().unwrap().as_millisecond(),
      1_796_700_000_000
    );
    assert_eq!(
      inst.next_close_at().unwrap().as_millisecond(),
      1_796_780_000_000
    );
    assert_eq!(
      inst.scheduled_delist_at().unwrap().as_millisecond(),
      1_800_000_000_000
    );
    let inst_json = serde_json::to_string(&instruments).unwrap();
    assert_eq!(
      serde_json::from_str::<Page<Instrument>>(&inst_json).unwrap(),
      instruments
    );
    assert_eq!(instruments.into_results().len(), 1);

    // Empty Page.
    let empty_page: Page<Ticker> = serde_json::from_str(r#"{"results":[]}"#).unwrap();
    assert!(empty_page.is_empty());
    assert_eq!(empty_page.len(), 0);
    assert!(empty_page.next_cursor().is_none());
    assert!(empty_page.prev_cursor().is_none());
    assert_eq!(
      serde_json::from_str::<Page<Ticker>>(&serde_json::to_string(&empty_page).unwrap()).unwrap(),
      empty_page
    );
    assert!(empty_page.into_results().is_empty());

    // Ticker getters & round-trip.
    let ticker: Ticker = serde_json::from_str(
      r#"{
        "symbol": "BTC-PERP",
        "mark_price": "95000.25",
        "index_price": "95001.00",
        "updated_at": 1796621764986
      }"#,
    )
    .unwrap();
    assert_eq!(ticker.symbol(), "BTC-PERP");
    assert_eq!(
      ticker.mark_price(),
      Some(Decimal::from_str("95000.25").unwrap())
    );
    assert_eq!(
      ticker.index_price(),
      Some(Decimal::from_str("95001.00").unwrap())
    );
    assert_eq!(
      ticker.updated_at().unwrap().as_millisecond(),
      1_796_621_764_986
    );
    assert_eq!(
      serde_json::from_str::<Ticker>(&serde_json::to_string(&ticker).unwrap()).unwrap(),
      ticker
    );

    // Account, CrossSummary, IsolatedSummary getters & round-trip.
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
            "balance": "2400.00",
            "initial_margin": "500.00",
            "maintenance_margin": "250.00",
            "available": "1900.00"
          }
        ]
      }"#,
    )
    .unwrap();
    assert_eq!(
      account.unrealized_pnl(),
      Decimal::from_str("-150.25").unwrap()
    );
    assert_eq!(
      account.initial_margin(),
      Decimal::from_str("2000.00").unwrap()
    );
    assert_eq!(
      account.maintenance_margin(),
      Decimal::from_str("1000.00").unwrap()
    );
    assert_eq!(
      account.cross().balance(),
      Decimal::from_str("10000.50").unwrap()
    );
    assert_eq!(
      account.cross().initial_margin(),
      Decimal::from_str("1500.00").unwrap()
    );
    assert_eq!(
      account.cross().maintenance_margin(),
      Decimal::from_str("750.00").unwrap()
    );
    assert_eq!(
      account.cross().available(),
      Decimal::from_str("8500.50").unwrap()
    );
    let iso = &account.isolated()[0];
    assert_eq!(iso.symbol(), "XAU-SWAP");
    assert_eq!(iso.allocated(), Decimal::from_str("2500.00").unwrap());
    assert_eq!(iso.balance(), Decimal::from_str("2400.00").unwrap());
    assert_eq!(iso.initial_margin(), Decimal::from_str("500.00").unwrap());
    assert_eq!(
      iso.maintenance_margin(),
      Decimal::from_str("250.00").unwrap()
    );
    assert_eq!(iso.available(), Decimal::from_str("1900.00").unwrap());
    assert_eq!(
      serde_json::from_str::<Account>(&serde_json::to_string(&account).unwrap()).unwrap(),
      account
    );

    // Short Position getters & round-trip.
    let short_pos: Position = serde_json::from_str(
      r#"{
        "symbol": "BTC-PERP",
        "size": "-0.5",
        "entry_price": "96000.0",
        "mark_price": "95000.0",
        "unrealized_pnl": "500.0",
        "realized_pnl": "12.5",
        "cum_funding": "-3.25",
        "initial_margin": "950.0",
        "maintenance_margin": "475.0",
        "liquidation_price": "110000.0",
        "margin_mode": "isolated",
        "leverage": "20",
        "isolated_margin": "1000.0",
        "opened_at": 1796600000000,
        "updated_at": 1796620000000
      }"#,
    )
    .unwrap();
    assert!(short_pos.is_short());
    assert!(!short_pos.is_long());
    assert!(!short_pos.is_flat());
    assert_eq!(short_pos.symbol(), "BTC-PERP");
    assert_eq!(short_pos.size(), Decimal::from_str("-0.5").unwrap());
    assert_eq!(
      short_pos.entry_price(),
      Some(Decimal::from_str("96000.0").unwrap())
    );
    assert_eq!(
      short_pos.mark_price(),
      Some(Decimal::from_str("95000.0").unwrap())
    );
    assert_eq!(
      short_pos.unrealized_pnl(),
      Decimal::from_str("500.0").unwrap()
    );
    assert_eq!(short_pos.realized_pnl(), Decimal::from_str("12.5").unwrap());
    assert_eq!(short_pos.cum_funding(), Decimal::from_str("-3.25").unwrap());
    assert_eq!(
      short_pos.initial_margin(),
      Decimal::from_str("950.0").unwrap()
    );
    assert_eq!(
      short_pos.maintenance_margin(),
      Decimal::from_str("475.0").unwrap()
    );
    assert_eq!(
      short_pos.liquidation_price(),
      Some(Decimal::from_str("110000.0").unwrap())
    );
    assert_eq!(short_pos.margin_mode(), MarginMode::Isolated);
    assert_eq!(short_pos.leverage(), Some(Decimal::from(20u32)));
    assert_eq!(
      short_pos.isolated_margin(),
      Some(Decimal::from_str("1000.0").unwrap())
    );
    assert_eq!(
      short_pos.opened_at().unwrap().as_millisecond(),
      1_796_600_000_000
    );
    assert_eq!(
      short_pos.updated_at().unwrap().as_millisecond(),
      1_796_620_000_000
    );
    assert_eq!(
      serde_json::from_str::<Position>(&serde_json::to_string(&short_pos).unwrap()).unwrap(),
      short_pos
    );

    // Order, RejectDetail, PlacedOrders, CanceledOrders getters & round-trips.
    let order: Order = serde_json::from_str(
      r#"{
        "order_id": "550e8400-e29b-41d4-a716-446655440002",
        "client_order_id": "rej:2",
        "parent_order_id": "550e8400-e29b-41d4-a716-446655440000",
        "symbol": "BTC-PERP",
        "side": "buy",
        "size": "10",
        "reduce_only": true,
        "max_slippage": "0.01",
        "created_at": 1796621765000,
        "type": "stop_limit",
        "status": "rejected",
        "price": "95000",
        "trigger_price": "94500",
        "trigger_by": "mark",
        "fill_price": "95010",
        "reason": "account_limit_exceeded",
        "detail": {
          "limit": "market_notional",
          "max": "500000",
          "value": "950000"
        }
      }"#,
    )
    .unwrap();
    assert_eq!(
      std::format!("{}", order.order_id()),
      "550e8400-e29b-41d4-a716-446655440002"
    );
    assert_eq!(order.client_order_id().unwrap(), "rej:2");
    assert_eq!(
      std::format!("{}", order.parent_order_id().unwrap()),
      "550e8400-e29b-41d4-a716-446655440000"
    );
    assert_eq!(order.symbol().unwrap(), "BTC-PERP");
    assert_eq!(order.side(), Side::Buy);
    assert_eq!(order.size(), Some(Decimal::TEN));
    assert!(order.reduce_only());
    assert_eq!(
      order.max_slippage(),
      Some(Decimal::from_str("0.01").unwrap())
    );
    assert_eq!(order.created_at().as_millisecond(), 1_796_621_765_000);
    assert_eq!(order.order_type(), &OrderType::StopLimit);
    assert_eq!(order.status(), &OrderStatus::Rejected);
    assert_eq!(order.price(), Some(Decimal::from(95_000u32)));
    assert_eq!(order.trigger_price(), Some(Decimal::from(94_500u32)));
    assert_eq!(order.trigger_by(), Some(TriggerBy::Mark));
    assert_eq!(order.fill_price(), Some(Decimal::from(95_010u32)));
    assert!(order.reason().unwrap().is_reject());
    assert_eq!(
      order.reject_reason(),
      Some(&RejectReason::AccountLimitExceeded)
    );
    assert!(order.cancel_reason().is_none());
    let detail = order.detail().unwrap();
    assert_eq!(detail.limit(), &AccountLimit::MarketNotional);
    assert_eq!(detail.max(), Decimal::from(500_000u32));
    assert_eq!(detail.value(), Decimal::from(950_000u32));
    assert_eq!(
      serde_json::from_str::<Order>(&serde_json::to_string(&order).unwrap()).unwrap(),
      order
    );

    let placed_empty: PlacedOrders = serde_json::from_str(r#"{"placed":[]}"#).unwrap();
    assert!(placed_empty.is_empty());
    assert_eq!(placed_empty.len(), 0);
    assert_eq!(
      serde_json::from_str::<PlacedOrders>(&serde_json::to_string(&placed_empty).unwrap()).unwrap(),
      placed_empty
    );
    assert!(placed_empty.into_placed().is_empty());

    let canceled_empty: CanceledOrders = serde_json::from_str(r#"{"canceled":[]}"#).unwrap();
    assert!(canceled_empty.is_empty());
    assert_eq!(canceled_empty.len(), 0);
    assert_eq!(
      serde_json::from_str::<CanceledOrders>(&serde_json::to_string(&canceled_empty).unwrap())
        .unwrap(),
      canceled_empty
    );
    assert!(canceled_empty.into_canceled().is_empty());

    // Fill getters & round-trip.
    let fill: Fill = serde_json::from_str(
      r#"{
        "trade_id": "660e8400-e29b-41d4-a716-446655440000",
        "order_id": "550e8400-e29b-41d4-a716-446655440004",
        "client_order_id": "fill:1",
        "symbol": "BTC-PERP",
        "type": "settlement_market_delisted",
        "side": "sell",
        "size": "0.5",
        "price": "95012.34",
        "created_at": 1796621767500
      }"#,
    )
    .unwrap();
    assert_eq!(
      std::format!("{}", fill.trade_id()),
      "660e8400-e29b-41d4-a716-446655440000"
    );
    assert_eq!(
      std::format!("{}", fill.order_id().unwrap()),
      "550e8400-e29b-41d4-a716-446655440004"
    );
    assert_eq!(fill.client_order_id().unwrap(), "fill:1");
    assert_eq!(fill.symbol().unwrap(), "BTC-PERP");
    assert_eq!(fill.trade_type(), &TradeType::SettlementMarketDelisted);
    assert_eq!(fill.side(), Side::Sell);
    assert_eq!(fill.size(), Decimal::from_str("0.5").unwrap());
    assert_eq!(fill.price(), Decimal::from_str("95012.34").unwrap());
    assert_eq!(fill.created_at().as_millisecond(), 1_796_621_767_500);
    assert_eq!(
      serde_json::from_str::<Fill>(&serde_json::to_string(&fill).unwrap()).unwrap(),
      fill
    );

    // ErrorBody None retry_after & Display.
    let simple_err: ErrorBody =
      serde_json::from_str(r#"{"error_code":"not_found","error_message":"missing route"}"#)
        .unwrap();
    assert_eq!(simple_err.retry_after(), None);
    assert_eq!(simple_err.retry_after_ms(), None);
    assert_eq!(simple_err.server_time(), None);
    assert_eq!(simple_err.server_time_ms(), None);
    assert!(simple_err.error_fields().is_none());
    assert!(simple_err.order().is_none());
    assert_eq!(std::format!("{simple_err}"), "not_found: missing route");

    // MarketStats, PerpetualFunding, SwapFunding, ListingFunding, IndicativeQuotes getters.
    let raw_stats = include_str!("../tests/fixtures/live_mainnet_stats.json");
    let stats: MarketStats = serde_json::from_str(raw_stats).unwrap();
    assert_eq!(
      stats.total_volume_24h(),
      Decimal::from_str("1287466594.948215").unwrap()
    );
    assert_eq!(
      stats.cumulative_volume(),
      Decimal::from_str("528169870600.738935").unwrap()
    );
    assert_eq!(
      stats.tvl(),
      Decimal::from_str("183673902.884564438319").unwrap()
    );
    assert_eq!(stats.loss_refund().refunded_24h(), Decimal::ZERO);

    let btc = &stats.listings()[0];
    assert_eq!(
      btc.mark_price(),
      Decimal::from_str("47763.4859955526").unwrap()
    );
    assert_eq!(
      btc.volume_24h(),
      Decimal::from_str("469458305.277896").unwrap()
    );
    assert_eq!(
      btc.open_interest().long_open_interest(),
      Decimal::from_str("53359643.419787641673834390000").unwrap()
    );
    assert_eq!(
      btc.open_interest().short_open_interest(),
      Decimal::from_str("25134211.754675879775183770000").unwrap()
    );
    assert_eq!(
      btc.base_spread_bps(),
      Some(Decimal::from_str("1.0049517743422124281550460000").unwrap())
    );

    let mut perp_funding_enum = *btc.funding().unwrap();
    assert!(perp_funding_enum.is_perpetual());
    assert!(!perp_funding_enum.is_swap());
    assert!(perp_funding_enum.try_unwrap_swap_ref().is_err());
    assert!(perp_funding_enum.try_unwrap_swap_mut().is_err());
    assert!(perp_funding_enum.try_unwrap_swap().is_err());
    let perp = *perp_funding_enum.unwrap_perpetual_ref();
    let mut expected_perp = perp;
    assert_eq!(perp_funding_enum.unwrap_perpetual_mut(), &mut expected_perp);
    assert_eq!(perp_funding_enum.try_unwrap_perpetual_ref(), Ok(&perp));
    assert_eq!(
      perp_funding_enum.try_unwrap_perpetual_mut(),
      Ok(&mut expected_perp)
    );
    assert_eq!(perp_funding_enum.try_unwrap_perpetual(), Ok(perp));
    assert_eq!(perp_funding_enum.unwrap_perpetual(), perp);
    assert_eq!(
      perp.last().annualized_rate(),
      Decimal::from_str("-0.03413").unwrap()
    );
    assert_eq!(
      perp.last().interval_rate(),
      Decimal::from_str("-0.00003117").unwrap()
    );
    assert!(perp.next().is_some());
    assert_eq!(perp.interval_seconds(), 28_800);
    assert_eq!(perp.next_timestamp().as_second(), 1_796_630_400);

    let quotes = btc.quotes().unwrap();
    assert!(quotes.updated_at().as_second() > 0);
    assert_eq!(
      quotes.base().unwrap().bid(),
      Decimal::from_str("47771.04").unwrap()
    );
    assert_eq!(
      quotes.base().unwrap().ask(),
      Decimal::from_str("47775.84").unwrap()
    );
    assert!(quotes.size_1k().is_some());
    assert!(quotes.size_100k().is_some());

    let xau = &stats.listings()[1];
    let mut swap_funding_enum = *xau.funding().unwrap();
    assert!(swap_funding_enum.is_swap());
    assert!(!swap_funding_enum.is_perpetual());
    assert!(swap_funding_enum.try_unwrap_perpetual_ref().is_err());
    assert!(swap_funding_enum.try_unwrap_perpetual_mut().is_err());
    assert!(swap_funding_enum.try_unwrap_perpetual().is_err());
    let swap = *swap_funding_enum.unwrap_swap_ref();
    let mut expected_swap = swap;
    assert_eq!(swap_funding_enum.unwrap_swap_mut(), &mut expected_swap);
    assert_eq!(swap_funding_enum.try_unwrap_swap_ref(), Ok(&swap));
    assert_eq!(
      swap_funding_enum.try_unwrap_swap_mut(),
      Ok(&mut expected_swap)
    );
    assert_eq!(swap_funding_enum.try_unwrap_swap(), Ok(swap));
    assert_eq!(swap_funding_enum.unwrap_swap(), swap);
    let swap_last = swap.last().unwrap();
    assert_eq!(
      swap_last.annualized_long_rate(),
      Decimal::from_str("0.05788").unwrap()
    );
    assert_eq!(
      swap_last.annualized_short_rate(),
      Decimal::from_str("0.02561").unwrap()
    );
    assert_eq!(
      swap_last.interval_long_rate(),
      Decimal::from_str("0.0001608").unwrap()
    );
    assert_eq!(
      swap_last.interval_short_rate(),
      Decimal::from_str("0.00007113").unwrap()
    );
    assert_eq!(swap.next_timestamp().unwrap().as_second(), 1_796_681_100);

    // SwapFunding with null next_timestamp exercises optional_timestamp_seconds None paths.
    let swap_null: SwapFunding = serde_json::from_str(
      r#"{"last":null,"next":null,"interval_seconds":86400,"next_timestamp":null}"#,
    )
    .unwrap();
    assert!(swap_null.next_timestamp().is_none());
    let swap_null_json = serde_json::to_string(&swap_null).unwrap();
    assert!(swap_null_json.contains(r#""next_timestamp":null"#));
    assert_eq!(
      serde_json::from_str::<SwapFunding>(&swap_null_json).unwrap(),
      swap_null
    );
    assert!(matches!(
      serde_json::from_str::<ListingFunding>(&swap_null_json).unwrap(),
      ListingFunding::Swap(_)
    ));
  }

  #[test]
  fn timestamp_serde_helpers_none_and_out_of_range_paths() {
    #[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    struct RawOptionalMillis {
      #[serde(with = "crate::utils::serde::optional_timestamp_millis")]
      ts: Option<jiff::Timestamp>,
    }

    let none_val = RawOptionalMillis { ts: None };
    let json = serde_json::to_string(&none_val).unwrap();
    assert_eq!(json, r#"{"ts":null}"#);
    assert_eq!(
      serde_json::from_str::<RawOptionalMillis>(&json).unwrap(),
      none_val
    );
    assert!(serde_json::from_str::<RawOptionalMillis>(r#"{"ts":9223372036854775807}"#).is_err());

    assert!(
      serde_json::from_str::<Fill>(
        r#"{
          "trade_id": "660e8400-e29b-41d4-a716-446655440000",
          "order_id": null,
          "client_order_id": null,
          "symbol": null,
          "type": "trade",
          "side": "buy",
          "size": "1",
          "price": "100",
          "created_at": 9223372036854775807
        }"#,
      )
      .is_err()
    );

    assert!(
      serde_json::from_str::<crate::stats::PerpetualFunding>(
        r#"{
          "last": {"annualized_rate": "0", "interval_rate": "0"},
          "next": null,
          "interval_seconds": 28800,
          "next_timestamp": 9223372036854775807
        }"#,
      )
      .is_err()
    );

    assert!(
      serde_json::from_str::<crate::stats::SwapFunding>(
        r#"{
          "last": null,
          "next": null,
          "interval_seconds": 86400,
          "next_timestamp": 9223372036854775807
        }"#,
      )
      .is_err()
    );
  }
}

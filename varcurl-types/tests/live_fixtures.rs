//! Offline `strict-serde` regression fixtures captured from live Variational Omni mainnet and
//! testnet endpoints.

#![cfg(all(feature = "std", feature = "serde"))]

use core::str::FromStr as _;

use varcurl_types::{
  Decimal,
  error::{ErrorBody, ErrorCode},
  stats::{ContractType, MarketStats},
};

#[test]
fn live_mainnet_stats_fixture_decodes_and_round_trips() {
  let raw = include_str!("fixtures/live_mainnet_stats.json");
  let stats: MarketStats = serde_json::from_str(raw).expect("mainnet stats fixture decodes");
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
  assert!(btc.funding().expect("btc funding").is_perpetual());
  assert!(btc.quotes().expect("btc quotes").size_1m().is_some());

  let xau = &stats.listings()[1];
  assert_eq!(xau.ticker(), "XAU-SWAP");
  assert_eq!(xau.contract_type(), ContractType::Swap);
  let swap_funding = xau.funding().expect("xau funding").unwrap_swap_ref();
  assert_eq!(swap_funding.interval_seconds(), 86_400);
  assert!(swap_funding.last().is_some());
  assert!(swap_funding.next().is_some());

  let cocoa = &stats.listings()[3];
  assert_eq!(cocoa.ticker(), "COCOA-SWAP");
  assert!(cocoa.quotes().is_none());
  assert!(cocoa.base_spread_bps().is_none());

  let reserialized = serde_json::to_string(&stats).expect("mainnet stats reserializes");
  let reparsed: MarketStats = serde_json::from_str(&reserialized).expect("mainnet stats reparses");
  assert_eq!(reparsed, stats);
}

#[test]
fn live_testnet_stats_fixture_decodes_and_round_trips() {
  let raw = include_str!("fixtures/live_testnet_stats.json");
  let stats: MarketStats = serde_json::from_str(raw).expect("testnet stats fixture decodes");
  assert_eq!(stats.num_markets(), 397);
  assert_eq!(stats.listings().len(), 4);
  assert_eq!(stats.loss_refund().pool_size(), Decimal::ZERO);
  assert_eq!(
    stats.open_interest(),
    Decimal::from_str("285969809.05739407974256634450").unwrap()
  );

  let btc = &stats.listings()[0];
  assert_eq!(btc.ticker(), "BTC-PERP");
  assert_eq!(btc.contract_type(), ContractType::Perpetual);
  assert!(btc.funding().expect("btc funding").is_perpetual());
  assert!(btc.quotes().expect("btc quotes").size_1m().is_some());

  let op = &stats.listings()[1];
  assert_eq!(op.ticker(), "OP-PERP");
  assert_eq!(op.contract_type(), ContractType::Perpetual);
  assert!(op.quotes().expect("op quotes").size_1m().is_none());

  let xau = &stats.listings()[2];
  assert_eq!(xau.ticker(), "XAU-SWAP");
  assert_eq!(xau.contract_type(), ContractType::Swap);
  assert!(xau.quotes().is_none());
  assert!(xau.base_spread_bps().is_none());
  let swap_funding = xau.funding().expect("xau funding").unwrap_swap_ref();
  assert_eq!(swap_funding.interval_seconds(), 86_400);
  assert!(swap_funding.last().is_some());
  assert!(swap_funding.next().is_some());

  let us500 = &stats.listings()[3];
  assert_eq!(us500.ticker(), "US500-SWAP");
  assert_eq!(us500.contract_type(), ContractType::Swap);
  assert!(us500.quotes().is_none());

  let reserialized = serde_json::to_string(&stats).expect("testnet stats reserializes");
  let reparsed: MarketStats = serde_json::from_str(&reserialized).expect("testnet stats reparses");
  assert_eq!(reparsed, stats);
}

#[test]
fn live_error_bodies_fixture_decodes_and_round_trips() {
  let raw = include_str!("fixtures/live_error_bodies.json");
  let errors: Vec<ErrorBody> = serde_json::from_str(raw).expect("error bodies fixture decodes");
  assert_eq!(errors.len(), 6);
  assert_eq!(errors[0].error_code(), &ErrorCode::MissingCredentials);
  assert_eq!(errors[1].error_code(), &ErrorCode::MalformedCredentials);
  assert_eq!(errors[2].error_code(), &ErrorCode::TimestampOutOfWindow);
  assert_eq!(errors[3].error_code(), &ErrorCode::UnknownKey);
  assert_eq!(errors[4].error_code(), &ErrorCode::NotFound);
  assert_eq!(errors[5].error_code(), &ErrorCode::IpNotAllowed);

  let reserialized = serde_json::to_string(&errors).expect("error bodies reserialize");
  let reparsed: Vec<ErrorBody> = serde_json::from_str(&reserialized).expect("error bodies reparse");
  assert_eq!(reparsed, errors);
}

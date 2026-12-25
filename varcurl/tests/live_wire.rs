//! Live Variational Omni public wire-contract integration tests (`strict-serde` + real REST).
//!
//! All tests in this file are `#[ignore]` so offline CI stays fast and deterministic.
//! Tier 0 (`tier0_*`) requires zero secrets and runs against Variational's public unauthenticated
//! market statistics endpoint (`GET /metadata/v2/stats`) on both Mainnet and Testnet via
//! `.github/workflows/live-public.yml`.
//!
//! Every `/v1/*` route on `https://api.omni.variational.io` and
//! `https://api.omni.testnet.variational.io` requires Ed25519 signing credentials (`read` or
//! `trade` scope) and returns HTTP `401` (`missing_credentials`) without them. Variational Omni
//! currently publishes a REST-only API (no public WebSocket API yet).

#![cfg(all(
  feature = "std",
  feature = "serde",
  any(feature = "ureq", feature = "reqwest")
))]

use std::{fmt::Write as _, thread, time::Duration};

#[cfg(feature = "reqwest")]
use varcurl::ReqwestHttpClient;
#[cfg(feature = "ureq")]
use varcurl::UreqHttpClient;
use varcurl::{
  HttpClientError,
  http::parse_rate_limit_headers,
  proto::{EndpointOptions, Environment, http::GetMarketStats},
  transport::HttpClientOptions,
  types::stats::{ContractType, ListingFunding, MarketStats},
};

/// Unauthenticated Variational Omni Testnet legacy stats host serving `GET /metadata/v2/stats`.
///
/// Official Variational documentation publishes the Mainnet host
/// (`omni-client-api.prod.ap-northeast-1.variational.io`); the Testnet host serves the identical
/// schema over Testnet's listed markets.
const TESTNET_LEGACY_STATS_BASE_URL: &str =
  "https://omni-client-api.testnet.ap-northeast-1.variational.io";

/// Pacing between public `GET /metadata/v2/stats` requests in milliseconds.
///
/// Published Variational Legacy API rate limits (`https://docs.variational.io/technical-documentation/api.md`,
/// "Rate Limits"):
/// - Per IP: 10 requests per 10 seconds (1 req/s).
/// - Global: 1,000 requests per minute (shared with `/metadata/stats`).
///
/// Waiting 2,000 ms between requests caps the suite at <= 5 requests per 10 seconds (<= 50% of
/// the published per-IP limit and <= 3% of the global limit).
const PACE_MS: u64 = 2_000;

fn pace() {
  thread::sleep(Duration::from_millis(PACE_MS));
}

fn target_environment() -> Environment {
  match std::env::var("VARCURL_LIVE_ENV")
    .unwrap_or_else(|_| String::from("mainnet"))
    .to_ascii_lowercase()
    .as_str()
  {
    "mainnet" => Environment::Mainnet,
    "testnet" => Environment::Testnet,
    other => panic!("unsupported VARCURL_LIVE_ENV={other:?}; expected `mainnet` or `testnet`"),
  }
}

fn endpoint_options(env: Environment) -> EndpointOptions {
  match env {
    Environment::Mainnet => EndpointOptions::official(Environment::Mainnet),
    Environment::Testnet => EndpointOptions::official(Environment::Testnet)
      .with_legacy_stats_base_url(TESTNET_LEGACY_STATS_BASE_URL),
  }
}

fn http_client_options() -> HttpClientOptions {
  HttpClientOptions::new()
    .with_connect_timeout(Duration::from_secs(10))
    .with_timeout(Duration::from_secs(20))
}

fn record_failure(failures: &mut Vec<String>, label: &str, detail: impl std::fmt::Display) {
  let entry = format!("{label}: {detail}");
  eprintln!("FAIL {entry}");
  failures.push(entry);
}

fn check_cond(failures: &mut Vec<String>, label: &str, cond: bool, detail: &str) {
  if !cond {
    record_failure(failures, label, detail);
  }
}

fn finish_live_failures(suite: &str, failures: &[String]) {
  if !failures.is_empty() {
    let mut msg = format!("{suite} recorded {} failure(s):\n", failures.len());
    for (idx, failure) in failures.iter().enumerate() {
      let _ = writeln!(msg, "  {}. {failure}", idx + 1);
    }
    panic!("{msg}");
  }
}

fn run_call<T, E: std::fmt::Debug>(
  failures: &mut Vec<String>,
  label: &str,
  result: Result<T, HttpClientError<E>>,
) -> Option<T> {
  match result {
    Ok(val) => Some(val),
    Err(err) => {
      record_failure(failures, label, format!("{err:?}"));
      None
    }
  }
}

fn verify_market_stats(failures: &mut Vec<String>, label: &str, stats: &MarketStats) {
  check_cond(failures, label, stats.num_markets() > 0, "num_markets == 0");
  check_cond(
    failures,
    label,
    !stats.listings().is_empty(),
    "listings is empty",
  );
  check_cond(
    failures,
    label,
    usize::try_from(stats.num_markets()).is_ok_and(|n| n >= stats.listings().len()),
    "num_markets < listings.len()",
  );
  check_cond(
    failures,
    label,
    !stats.total_volume_24h().is_negative(),
    "total_volume_24h is negative",
  );
  check_cond(
    failures,
    label,
    stats.cumulative_volume().is_positive(),
    "cumulative_volume <= 0",
  );
  check_cond(failures, label, stats.tvl().is_positive(), "tvl <= 0");
  check_cond(
    failures,
    label,
    !stats.open_interest().is_negative(),
    "open_interest is negative",
  );
  check_cond(
    failures,
    label,
    !stats.loss_refund().pool_size().is_negative()
      && !stats.loss_refund().refunded_24h().is_negative(),
    "loss_refund contains negative amount",
  );

  let mut perp_count = 0usize;
  let mut swap_count = 0usize;
  let mut positive_mark_count = 0usize;
  let mut positive_quote_count = 0usize;

  for listing in stats.listings() {
    let ticker = listing.ticker().as_str();
    if ticker.is_empty() {
      record_failure(failures, label, "listing has empty ticker");
      continue;
    }
    if listing.mark_price().is_negative() {
      record_failure(
        failures,
        label,
        format!(
          "{ticker}: mark_price is negative ({})",
          listing.mark_price()
        ),
      );
    } else if listing.mark_price().is_positive() {
      positive_mark_count += 1;
    }
    if listing.volume_24h().is_negative() {
      record_failure(
        failures,
        label,
        format!(
          "{ticker}: volume_24h is negative ({})",
          listing.volume_24h()
        ),
      );
    }
    let oi = listing.open_interest();
    if oi.long_open_interest().is_negative() || oi.short_open_interest().is_negative() {
      record_failure(failures, label, format!("{ticker}: negative open_interest"));
    }

    match listing.contract_type() {
      ContractType::Perpetual => perp_count += 1,
      ContractType::Swap => swap_count += 1,
    }

    if let Some(funding) = listing.funding() {
      match (listing.contract_type(), funding) {
        (ContractType::Perpetual, ListingFunding::Perpetual(perp)) => {
          if perp.interval_seconds() == 0 {
            record_failure(
              failures,
              label,
              format!("{ticker}: perpetual funding interval_seconds == 0"),
            );
          }
          if perp.next_timestamp().as_second() <= 0 {
            record_failure(
              failures,
              label,
              format!("{ticker}: perpetual funding next_timestamp <= 0"),
            );
          }
        }
        (ContractType::Swap, ListingFunding::Swap(swap)) => {
          if swap.interval_seconds() == 0 {
            record_failure(
              failures,
              label,
              format!("{ticker}: swap funding interval_seconds == 0"),
            );
          }
          if swap.last().is_none() && swap.next().is_none() {
            record_failure(
              failures,
              label,
              format!("{ticker}: swap funding has neither last nor next"),
            );
          }
          if swap.next().is_some() && swap.next_timestamp().is_none() {
            record_failure(
              failures,
              label,
              format!("{ticker}: swap funding has next without next_timestamp"),
            );
          }
        }
        (contract_type, other) => {
          record_failure(
            failures,
            label,
            format!("{ticker}: contract_type {contract_type} mismatched funding {other:?}"),
          );
        }
      }
    }

    if let Some(quotes) = listing.quotes() {
      if quotes.updated_at().as_second() <= 0 {
        record_failure(failures, label, format!("{ticker}: quotes.updated_at <= 0"));
      }
      for (tier_name, maybe_quote) in [
        ("base", quotes.base()),
        ("size_1k", quotes.size_1k()),
        ("size_100k", quotes.size_100k()),
        ("size_1m", quotes.size_1m()),
      ] {
        if let Some(quote) = maybe_quote {
          if quote.bid().is_negative() || quote.ask().is_negative() {
            record_failure(
              failures,
              label,
              format!(
                "{ticker}.{tier_name}: negative quote bid={} ask={}",
                quote.bid(),
                quote.ask()
              ),
            );
          }
          if quote.ask() < quote.bid() {
            record_failure(
              failures,
              label,
              format!(
                "{ticker}.{tier_name}: crossed quote bid={} > ask={}",
                quote.bid(),
                quote.ask()
              ),
            );
          }
          if tier_name == "base" && quote.bid().is_positive() && quote.ask().is_positive() {
            positive_quote_count += 1;
          }
        }
      }
    }
  }

  check_cond(
    failures,
    label,
    perp_count > 0,
    "no perpetual listings discovered",
  );
  check_cond(
    failures,
    label,
    positive_mark_count > 0,
    "no listings with positive mark_price",
  );
  check_cond(
    failures,
    label,
    positive_quote_count > 0,
    "no listings with positive indicative base quotes",
  );
  eprintln!(
    "OK {label}: num_markets={} listings={} (perpetuals={perp_count}, swaps={swap_count}, quoted_base={positive_quote_count})",
    stats.num_markets(),
    stats.listings().len(),
  );
}

#[cfg(feature = "ureq")]
#[test]
#[ignore = "hits live Variational legacy public stats REST API; run via live-public.yml"]
fn tier0_public_rest_strict_serde() {
  let env = target_environment();
  let client = UreqHttpClient::from_options(&endpoint_options(env), &http_client_options())
    .expect("Variational endpoint and HTTP client options are valid");
  let mut failures = Vec::new();
  let label = format!("GetMarketStats sync ({env}, GET /metadata/v2/stats)");

  if let Some(resp) = run_call(&mut failures, &label, client.execute(&GetMarketStats)) {
    check_cond(
      &mut failures,
      &label,
      resp.status().as_u16() == 200,
      "HTTP status != 200",
    );
    let _rl = parse_rate_limit_headers(resp.headers());
    let stats = resp.into_body();
    verify_market_stats(&mut failures, &label, &stats);
  }
  pace();

  finish_live_failures("tier0_public_rest_strict_serde", &failures);
}

#[cfg(feature = "reqwest")]
#[tokio::test(flavor = "current_thread")]
#[ignore = "hits live Variational legacy public stats REST API via reqwest; run via live-public.yml"]
async fn tier0_public_rest_async_strict_serde() {
  let env = target_environment();
  let client = ReqwestHttpClient::from_options(&endpoint_options(env), &http_client_options())
    .expect("Variational endpoint and HTTP client options are valid");
  let mut failures = Vec::new();
  let label = format!("GetMarketStats async ({env}, GET /metadata/v2/stats)");

  pace();
  if let Some(resp) = run_call(&mut failures, &label, client.execute(&GetMarketStats).await) {
    check_cond(
      &mut failures,
      &label,
      resp.status().as_u16() == 200,
      "HTTP status != 200",
    );
    let _rl = parse_rate_limit_headers(resp.headers());
    let stats = resp.into_body();
    verify_market_stats(&mut failures, &label, &stats);
  }

  finish_live_failures("tier0_public_rest_async_strict_serde", &failures);
}

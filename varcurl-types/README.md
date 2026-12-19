<div align="center">

<h1>varcurl-types</h1>

[![GitHub][github-badge]][github-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]
[![CI][ci-badge]][ci-url]
[![Coverage][codecov-badge]][codecov-url]
[![License][license-badge]](#license)

**Pure `no_std` wire data models and `serde` codecs for Variational (Omni).**

Typed models for the REST `/v1` API and public `/metadata/v2/stats` with zero HTTP transport, I/O runtime, or cryptographic dependencies.

</div>

---

## What it is

`varcurl-types` holds the pure Layer 0 data models of `varcurl`: every request, response, error,
and pagination type defined by Variational Omni's OpenAPI 3.1 `/v1` specification, plus models for
the public read-only `/metadata/v2/stats` endpoint.

The crate uses `#![forbid(unsafe_code)]`, supports `no_std` (core-only and `alloc` tiers), and
contains no sockets, HTTP client, async runtime, or signing dependencies.

### Module layout

- Root primitives: `Decimal` (lossless string-serialized base-10 decimal), `Utf8Bytes`
  (re-exported from `packvec`), `OrderId`, `TradeId`, `Side`, `TriggerBy`, `MarginMode`,
  `ChildOrderSize`, `PricePrecision`, and (with `std` or `alloc`) `Symbol`, `ClientOrderId`,
  `Cursor`, `RequestId`, and `Page`.
- `market`: API availability (`Status`, `ApiStatus`), listed markets (`Instrument`,
  `MarketStatus`), and latest prices (`Ticker`).
- `account`: account equity and margin summaries (`Account`, `CrossSummary`, `IsolatedSummary`)
  and per-market positions (`Position`).
- `order`: order placement (`PlaceOrderBody`, `PlaceMarketOrder`, `PlaceLimitOrder`,
  `PlaceTakeProfitOrder`, `PlaceStopLossOrder`, `ChildOrderBody`, `TriggerOrderSize`), order
  lifecycle responses (`Order`, `OrderType`, `OrderStatus`, `RejectReason`, `CancelReason`,
  `OrderReason`, `RejectDetail`, `AccountLimit`, `PlacedOrders`, `CanceledOrders`), and typed query
  parameter models (`ListOrdersQuery`, `CancelOrderTarget`, `CancelOrdersTarget`, `HistoryQuery`).
- `fill`: confirmed trade records (`Fill`, `TradeType`).
- `stats`: public read-only `/metadata/v2/stats` market overview, perpetual/swap funding terms, and
  indicative OLP quotes (`MarketStats`, `MarketListing`, `ContractType`, `ListingFunding`,
  `IndicativeQuotes`).
- `error`: parse/validation errors and standard API error responses (`ErrorBody`, `ErrorCode`,
  `InvalidField`).

## Feature flags

`std` is enabled by default. `std` and `alloc` are independent tiers; neither implies the other,
and `serde` / `strict-serde` imply neither.

| Feature | Default | Enables |
|---------|:-------:|---------|
| `std` | yes | Standard library support and full heap-backed API models |
| `alloc` | | Full heap-backed API models without `std` |
| `serde` | | `serde` `Serialize` / `Deserialize` implementations |
| `strict-serde` | | `serde` + rejects unknown struct fields and unknown open-enum variants |

## Quick start

Parsing wire decimals and validating instrument price precision (works in pure `no_std` with no
features enabled):

```rust
use core::str::FromStr;
use varcurl_types::{Decimal, PricePrecision};

let precision = PricePrecision::new(2, 4, 6);
assert!(precision.is_valid_price(Decimal::from_str("123.456")?));
assert!(!precision.is_valid_price(Decimal::from_str("123.4567")?));
assert!(precision.is_valid_price(Decimal::from_str("0.001234")?));
# Ok::<(), varcurl_types::error::ParseDecimalError>(())
```

Deserializing an API error response (`serde` with `std` or `alloc`):

```rust
#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
  use varcurl_types::error::{ErrorBody, ErrorCode};

  let raw = r#"{"error_code":"rate_limited","error_message":"rate limit exceeded","retry_after_ms":1500}"#;
  let err: ErrorBody = serde_json::from_str(raw)?;
  assert_eq!(err.error_code(), &ErrorCode::RateLimited);
  assert_eq!(err.retry_after_ms(), Some(1500));
  Ok(())
}

#[cfg(not(all(feature = "serde", any(feature = "std", feature = "alloc"))))]
fn main() {}
```

## MSRV

MSRV: **1.95** (Edition 2024). The MSRV may be raised in a minor release.

## Disclaimer

This project is an independent, unofficial open-source SDK developed by the TideSift Authors. It is not affiliated with, endorsed by, sponsored by, or officially connected to Variational or any of its affiliates. All product names, trademarks, and registered trademarks are the property of their respective owners.

This software is provided "as is" and "as available", without warranty of any kind, express or implied, including but not limited to warranties of merchantability, fitness for a particular purpose, accuracy, reliability, or uninterrupted operation.

Digital asset, perpetual futures, and derivatives trading involve substantial risk of loss and are not suitable for every user. You are solely responsible for your API credentials, private keys, trading strategies, order execution, risk management, and compliance with Variational's terms of service and applicable laws and regulations in your jurisdiction. Test thoroughly on testnet (where available) or with small amounts before using real funds.

Nothing in this repository constitutes financial, investment, legal, or tax advice. To the maximum extent permitted by applicable law, the authors and contributors shall not be liable for any direct, indirect, incidental, special, consequential, or punitive damages, including trading losses, missed executions, liquidations, or loss of funds or data, arising out of or in connection with the use of or inability to use this software, even if advised of the possibility of such damages.

## License

`varcurl-types` is under the terms of both the MIT license and the Apache License (Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[github-badge]: https://img.shields.io/badge/github-tidesift%2Fvarcurl-164E63?style=flat-square&logo=github&logoColor=67E8F9&labelColor=09121F
[crates-badge]: https://img.shields.io/crates/v/varcurl-types?style=flat-square&logo=rust&logoColor=67E8F9&label=crates.io&labelColor=09121F&color=0891B2
[docs-badge]: https://img.shields.io/docsrs/varcurl-types?style=flat-square&logo=docsdotrs&logoColor=67E8F9&label=docs.rs&labelColor=09121F&color=0E7490
[ci-badge]: https://img.shields.io/github/actions/workflow/status/tidesift/varcurl/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=67E8F9&label=ci&labelColor=09121F
[codecov-badge]: https://img.shields.io/codecov/c/github/tidesift/varcurl?style=flat-square&logo=codecov&logoColor=22D3EE&label=coverage&labelColor=09121F
[license-badge]: https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1E3548?style=flat-square&labelColor=09121F

[github-url]: https://github.com/tidesift/varcurl
[crates-url]: https://crates.io/crates/varcurl-types
[docs-url]: https://docs.rs/varcurl-types
[ci-url]: https://github.com/tidesift/varcurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/varcurl

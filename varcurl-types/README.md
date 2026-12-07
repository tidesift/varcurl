<div align="center">
<h1>varcurl-types</h1>
</div>
<div align="center">

Pure `no_std` wire data models and `serde` codecs for Variational (Omni)'s REST `/v1` API and
public market statistics — zero HTTP transport, I/O runtime, or cryptographic dependencies.

[<img alt="github" src="https://img.shields.io/badge/github-tidesift/varcurl-8da0cb?style=for-the-badge&logo=Github" height="22">][Github-url]
[<img alt="Build" src="https://img.shields.io/github/actions/workflow/status/tidesift/varcurl/ci.yml?logo=Github-Actions&style=for-the-badge" height="22">][CI-url]
[<img alt="codecov" src="https://img.shields.io/codecov/c/gh/tidesift/varcurl?style=for-the-badge&logo=codecov" height="22">][codecov-url]

[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-varcurl--types-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" height="20">][doc-url]
[<img alt="crates.io" src="https://img.shields.io/crates/v/varcurl-types?style=for-the-badge&logo=rust" height="22">][crates-url]
<img alt="license" src="https://img.shields.io/badge/License-Apache%202.0/MIT-blue.svg?style=for-the-badge" height="22">

</div>

## What it is

`varcurl-types` holds the pure Layer 0 data models of `varcurl`: every request, response, error,
and pagination type defined by Variational Omni's OpenAPI 3.1 `/v1` specification, plus models for
the public read-only `/metadata/v2/stats` endpoint.

The crate uses `#![forbid(unsafe_code)]`, supports `no_std` (core-only and `alloc` tiers), and
contains no sockets, HTTP client, async runtime, or signing dependencies.

### Module layout

- Root primitives: `Decimal` (lossless string-serialized base-10 decimal), `OrderId`, `TradeId`,
  `Side`, `TriggerBy`, `MarginMode`, `ChildOrderSize`, `PricePrecision`, and (with `std` or
  `alloc`) `Symbol`, `ClientOrderId`, `Cursor`, `RequestId`, and `Page`.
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

## License

`varcurl-types` is under the terms of both the MIT license and the Apache License (Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[Github-url]: https://github.com/tidesift/varcurl/
[CI-url]: https://github.com/tidesift/varcurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/varcurl/
[doc-url]: https://docs.rs/varcurl-types
[crates-url]: https://crates.io/crates/varcurl-types

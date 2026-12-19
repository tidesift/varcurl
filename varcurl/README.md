<div align="center">

<h1>varcurl</h1>

[![GitHub][github-badge]][github-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]
[![CI][ci-badge]][ci-url]
[![Coverage][codecov-badge]][codecov-url]
[![License][license-badge]](#license)

**A Sans-I/O Variational (Omni) API client for Rust.**

Umbrella facade re-exporting `varcurl-types`, `varcurl-proto`, and optional `tidecurl-transport` sync/async HTTP (`ureq` / `reqwest`) clients.

</div>

---

## What it is

`varcurl` is the umbrella facade crate for Variational (Omni)'s API, re-exporting
[`varcurl-types`] (`types`) and [`varcurl-proto`] (`proto`) under a single dependency, with
optional Layer 2 synchronous and asynchronous HTTP clients built on `tidecurl-transport`.

## Feature flags

| Feature | Default | Enables |
|---------|---------|---------|
| `std` | yes | standard library support |
| `alloc` | | heap-backed wire models and protocol helpers in `no_std + alloc` environments |
| `serde` | | `serde` `Serialize` / `Deserialize` codecs and typed HTTP execution |
| `strict-serde` | | `serde` + rejects unknown fields and unknown enum variants during deserialization |
| `transport` | | generic `SyncHttpClient` and `AsyncHttpClient` backed by `tidecurl-transport` (requires `std`) |
| `ureq` | | `transport` + blocking `UreqHttpClient` (`ureq 3`) |
| `reqwest` | | `transport` + async `ReqwestHttpClient` (`reqwest 0.13`) |

## MSRV

MSRV: **1.95** (Edition 2024). The MSRV may be raised in a minor release.

## Disclaimer

This project is an independent, unofficial open-source SDK developed by the TideSift Authors. It is not affiliated with, endorsed by, sponsored by, or officially connected to Variational or any of its affiliates. All product names, trademarks, and registered trademarks are the property of their respective owners.

This software is provided "as is" and "as available", without warranty of any kind, express or implied, including but not limited to warranties of merchantability, fitness for a particular purpose, accuracy, reliability, or uninterrupted operation.

Digital asset, perpetual futures, and derivatives trading involve substantial risk of loss and are not suitable for every user. You are solely responsible for your API credentials, private keys, trading strategies, order execution, risk management, and compliance with Variational's terms of service and applicable laws and regulations in your jurisdiction. Test thoroughly on testnet (where available) or with small amounts before using real funds.

Nothing in this repository constitutes financial, investment, legal, or tax advice. To the maximum extent permitted by applicable law, the authors and contributors shall not be liable for any direct, indirect, incidental, special, consequential, or punitive damages, including trading losses, missed executions, liquidations, or loss of funds or data, arising out of or in connection with the use of or inability to use this software, even if advised of the possibility of such damages.

## License

`varcurl` is under the terms of both the MIT license and the Apache License (Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[`varcurl-proto`]: https://crates.io/crates/varcurl-proto
[`varcurl-types`]: https://crates.io/crates/varcurl-types
[github-badge]: https://img.shields.io/badge/github-tidesift%2Fvarcurl-164E63?style=flat-square&logo=github&logoColor=67E8F9&labelColor=09121F
[crates-badge]: https://img.shields.io/crates/v/varcurl?style=flat-square&logo=rust&logoColor=67E8F9&label=crates.io&labelColor=09121F&color=0891B2
[docs-badge]: https://img.shields.io/docsrs/varcurl?style=flat-square&logo=docsdotrs&logoColor=67E8F9&label=docs.rs&labelColor=09121F&color=0E7490
[ci-badge]: https://img.shields.io/github/actions/workflow/status/tidesift/varcurl/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=67E8F9&label=ci&labelColor=09121F
[codecov-badge]: https://img.shields.io/codecov/c/github/tidesift/varcurl?style=flat-square&logo=codecov&logoColor=22D3EE&label=coverage&labelColor=09121F
[license-badge]: https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1E3548?style=flat-square&labelColor=09121F

[github-url]: https://github.com/tidesift/varcurl
[crates-url]: https://crates.io/crates/varcurl
[docs-url]: https://docs.rs/varcurl
[ci-url]: https://github.com/tidesift/varcurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/varcurl

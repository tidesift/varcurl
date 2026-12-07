<div align="center">
<h1>varcurl</h1>
</div>
<div align="center">

A Sans-I/O **Variational (Omni) API** client family for Rust — pure `no_std` wire data models,
transport-blind protocol and Ed25519 signing cores, pluggable HTTP drivers, and a CLI.

[<img alt="github" src="https://img.shields.io/badge/github-tidesift/varcurl-8da0cb?style=for-the-badge&logo=Github" height="22">][Github-url]
[<img alt="Build" src="https://img.shields.io/github/actions/workflow/status/tidesift/varcurl/ci.yml?logo=Github-Actions&style=for-the-badge" height="22">][CI-url]
[<img alt="codecov" src="https://img.shields.io/codecov/c/gh/tidesift/varcurl?style=for-the-badge&logo=codecov" height="22">][codecov-url]

[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-varcurl-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" height="20">][doc-url]
[<img alt="crates.io" src="https://img.shields.io/crates/v/varcurl?style=for-the-badge&logo=rust" height="22">][crates-url]
<img alt="license" src="https://img.shields.io/badge/License-Apache%202.0/MIT-blue.svg?style=for-the-badge" height="22">

</div>

## Introduction

`varcurl` separates Variational Omni's wire models and protocol logic from I/O using a three-crate
Sans-I/O workspace architecture:

| Crate | Role |
|-------|------|
| [`varcurl`] | Umbrella facade re-exporting `varcurl-types` and `varcurl-proto`, plus future HTTP clients and CLI |
| [`varcurl-proto`] | Transport-blind Sans-I/O protocol core (endpoint resolution, REST codecs, rate-limit tracking, and Ed25519 request signing) |
| [`varcurl-types`] | Pure `no_std` wire data models and `serde` / `strict-serde` codecs for Variational Omni's REST `/v1` API and market statistics |

## Status

**Pre-release (`0.0.1`).** Under active development; the public API may change before `1.0`.

## MSRV

MSRV: **1.95** (Edition 2024). The MSRV may be raised in a minor release.

## License

`varcurl` is under the terms of both the MIT license and the Apache License (Version 2.0).

See [LICENSE-APACHE](LICENSE-APACHE), [LICENSE-MIT](LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[`varcurl`]: https://crates.io/crates/varcurl
[`varcurl-proto`]: https://crates.io/crates/varcurl-proto
[`varcurl-types`]: https://crates.io/crates/varcurl-types
[Github-url]: https://github.com/tidesift/varcurl/
[CI-url]: https://github.com/tidesift/varcurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/varcurl/
[doc-url]: https://docs.rs/varcurl
[crates-url]: https://crates.io/crates/varcurl

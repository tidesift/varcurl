<div align="center">

<h1>varcurl-proto</h1>

[![GitHub][github-badge]][github-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]
[![CI][ci-badge]][ci-url]
[![Coverage][codecov-badge]][codecov-url]
[![License][license-badge]](#license)

**Transport-blind Sans-I/O protocol core for Variational (Omni).**

Endpoint resolution, typed REST `/v1` codecs, sliding-window rate-limit accounting, and pure-Rust Ed25519 request signing — no sockets, no async runtime, no system clock.

</div>

---

## What it is

`varcurl-proto` is the transport-blind Sans-I/O protocol core for Variational (Omni)'s API,
layered directly above [`varcurl-types`]. It owns no sockets, threads, async runtime, or system
clock.

## MSRV

MSRV: **1.95** (Edition 2024). The MSRV may be raised in a minor release.

## License

`varcurl-proto` is under the terms of both the MIT license and the Apache License (Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[`varcurl-types`]: https://crates.io/crates/varcurl-types
[github-badge]: https://img.shields.io/badge/github-tidesift%2Fvarcurl-164E63?style=flat-square&logo=github&logoColor=67E8F9&labelColor=09121F
[crates-badge]: https://img.shields.io/crates/v/varcurl-proto?style=flat-square&logo=rust&logoColor=67E8F9&label=crates.io&labelColor=09121F&color=0891B2
[docs-badge]: https://img.shields.io/docsrs/varcurl-proto?style=flat-square&logo=docsdotrs&logoColor=67E8F9&label=docs.rs&labelColor=09121F&color=0E7490
[ci-badge]: https://img.shields.io/github/actions/workflow/status/tidesift/varcurl/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=67E8F9&label=ci&labelColor=09121F
[codecov-badge]: https://img.shields.io/codecov/c/github/tidesift/varcurl?style=flat-square&logo=codecov&logoColor=22D3EE&label=coverage&labelColor=09121F
[license-badge]: https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1E3548?style=flat-square&labelColor=09121F

[github-url]: https://github.com/tidesift/varcurl
[crates-url]: https://crates.io/crates/varcurl-proto
[docs-url]: https://docs.rs/varcurl-proto
[ci-url]: https://github.com/tidesift/varcurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/varcurl

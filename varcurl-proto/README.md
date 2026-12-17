<div align="center">

<h1>varcurl-proto</h1>

[![GitHub][github-badge]][github-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]
[![CI][ci-badge]][ci-url]
[![Coverage][codecov-badge]][codecov-url]
[![License][license-badge]](#license)

**Transport-blind Sans-I/O protocol core for Variational (Omni).**

Typed REST `/v1` operations, two-phase Ed25519 signing boundaries, clock-skew tracking, and sliding-window rate-limit budgets — no sockets, no async runtime, no system clock.

</div>

---

## What it is

`varcurl-proto` is the transport-blind Sans-I/O protocol layer for Variational (Omni). It owns no
sockets, threads, async runtime, or system clock, allowing callers to drive the exact same REST
request encoding, canonical signing-message formatting, response decoding, clock-offset tracking,
and rate-limit accounting across async/sync HTTP clients, WebAssembly, or deterministic offline
tests.

Cryptographic primitives (`SHA-256` and `Ed25519` signing) are intentionally decoupled behind the
`RequestSigner` trait boundary so callers can plug in local signers, hardware security modules,
or remote KMS backends without coupling the protocol core to any cryptographic crate.

## MSRV

MSRV: **1.95** (Edition 2024). The MSRV may be raised in a minor release.

## License

`varcurl-proto` is under the terms of both the MIT license and the Apache License (Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[github-badge]: https://img.shields.io/badge/github-tidesift%2Fvarcurl-3B2F63?style=flat-square&logo=github&logoColor=A78BFA&labelColor=13111C
[crates-badge]: https://img.shields.io/crates/v/varcurl-proto?style=flat-square&logo=rust&logoColor=A78BFA&label=crates.io&labelColor=13111C&color=6D28D9
[docs-badge]: https://img.shields.io/docsrs/varcurl-proto?style=flat-square&logo=docsdotrs&logoColor=A78BFA&label=docs.rs&labelColor=13111C&color=5B21B6
[ci-badge]: https://img.shields.io/github/actions/workflow/status/tidesift/varcurl/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=A78BFA&label=ci&labelColor=13111C
[codecov-badge]: https://img.shields.io/codecov/c/github/tidesift/varcurl?style=flat-square&logo=codecov&logoColor=8B5CF6&label=coverage&labelColor=13111C
[license-badge]: https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-2A243B?style=flat-square&labelColor=13111C

[github-url]: https://github.com/tidesift/varcurl
[crates-url]: https://crates.io/crates/varcurl-proto
[docs-url]: https://docs.rs/varcurl-proto
[ci-url]: https://github.com/tidesift/varcurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/varcurl

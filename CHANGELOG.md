# Changelog

All notable changes to this crate are documented here. The project follows semantic versioning;
before 1.0, a minor bump (0.x to 0.y) signals a breaking change.

New entries go under `## Unreleased`. A release renames that section to `## X.Y.Z (YYYY-MM-DD)` and
opens a new, empty `## Unreleased` above it. `ci/changelog.sh` checks this structure on every pull
request, and `release.yml` publishes the released section as the GitHub Release notes.

## Unreleased

### Added

- Add live public `strict-serde` wire verification (`varcurl/tests/live_wire.rs`, `.github/workflows/live-public.yml`) exercising `GetMarketStats` (`GET /metadata/v2/stats`) across both sync (`ureq`) and async (`reqwest`) clients on Mainnet and Testnet, an offline exhaustive operation coverage guard (`varcurl/tests/live_coverage_guard.rs`) partitioning all 17 `varcurl-proto` operations, and sanitized offline Testnet stats regression fixtures (`varcurl-types/tests/fixtures/live_testnet_stats.json`, `varcurl-types/tests/live_fixtures.rs`).
- Implement Layer 2 HTTP clients in `varcurl` built on `tidecurl-transport` (`0.0.1`), exposing `build_raw_request`, `parse_rate_limit_headers`, `HttpClientError`, and generic `SyncHttpClient` / `AsyncHttpClient` (`UreqHttpClient` under `ureq`, `ReqwestHttpClient` under `reqwest`) with optional `RequestSigner` and `ClockOffsetTracker` integration while preserving pure `no_std` and independent `alloc` / `std` tiers.
- Initialize the three-crate `varcurl` workspace (`varcurl-types`, `varcurl-proto`, `varcurl`) and CI workflows.
- Implement Layer 0 `varcurl-types` (`no_std` core + independent `alloc` and `std` tiers, `#![forbid(unsafe_code)]`, `serde` and `strict-serde`) covering all Variational Omni OpenAPI 3.1.0 `/v1` schemas (`market`, `account`, `order`, `fill`, `error`, `Page`, `Decimal`, `PricePrecision`) and public `/metadata/v2/stats` models (`stats`), with OpenAPI and live-captured `strict-serde` fixture tests.
- Implement Layer 1A `varcurl-proto` transport-blind Sans-I/O protocol core (`no_std` core + independent `alloc`/`std` tiers, `#![forbid(unsafe_code)]`, `#![deny(missing_docs)]`): canonical mainnet/testnet/legacy endpoints (`Environment`, `Endpoints`, `EndpointOptions`), zero-crypto two-phase Ed25519 request signing boundaries (`PublicKeyHex`, `SignatureHex`, `BodySha256Hex`, `SignedHeaders`, `SignRequestContext`, `RequestSigner`, exact 7-line canonical message formatting), asymmetric clock-skew tracking (`ClockOffsetTracker`), sliding-window weight rate-limit budget with `x-ratelimit-*` header sync (`RateLimitHeaders`, `RateLimitBudget`), pluggable `JsonCodec` (`SerdeJson`), all 16 Variational Omni `/v1` REST operations (with 64 KiB `POST /v1/orders` ceiling, `202 Accepted` decoding, structured `ErrorBody` diagnostics, and `HistoryQuery` validation) plus unauthenticated `/metadata/v2/stats`, and offline unit tests.

### Changed

- **Breaking:** Preserve full HTTP responses on both success and decode failure in `varcurl::http`: `SyncHttpClient` and `AsyncHttpClient` `execute*` methods now return `Result<http::Response<Op::Response>, HttpClientError<T::Error>>` (call `.into_body()` for the decoded value), `HttpClientError::Decode` now wraps `FailedResponse<DecodeError>` (re-exported from `varcurl` and `varcurl::http`, decoded exclusively through `RawHttpResponse::decode_with`; bare `DecodeError` no longer converts into `HttpClientError`), and `parse_rate_limit_headers` now accepts `&http::HeaderMap` so it serves both successful and failed responses. `send_encoded` is unchanged.
- Adopt `vitrina` (`0.1`) across `varcurl-types` (preserving pure `no_std` core builds with `uuid_1` and independent `alloc`/`std` tiers) to derive constructors, getters, builders, `as_str`/`Display`, and enum helpers (`is_*`, `unwrap_*`, `try_unwrap_*`), dropping `is_variant`, `unwrap`, and `try_unwrap` from the workspace `derive_more` features.
- Replace inline string storage across `varcurl-types` with native `packvec` (`0.1.1`) `Utf8Bytes` (using `packvec`'s built-in `vitrina` feature), re-export `Utf8Bytes` at the crate root, add `from_static` on string value newtypes, and enable `TryFrom<Utf8Bytes>` on `Decimal` and closed string enums in pure `no_std` builds.
- `try_unwrap_*` enum helpers now return `Result<T, Self>` (`vitrina` convention) instead of `derive_more::TryUnwrapError<Self>`.
- Refresh crate README badge headers across `README.md`, `varcurl/README.md`, `varcurl-types/README.md`, and `varcurl-proto/README.md` with the 6-badge flat-square layout in the Variational Omni Void Navy + Electric Cyan palette.
- Adopt `tidecurl-utils` (`0.0.1`) across `varcurl-proto` for strict RFC 3986 `ValidatedEndpoint` / `EndpointUrlError` URL validation, `HttpMethod`, `EncodedBody`, `QueryBuilder`, `HttpStatusError`, `JsonError`, `JsonCodec` / `SerdeJson`, `ClockOffsetTracker`, `SlidingWindowBudget`, `parse_retry_after_secs`, SIMD hex encoding (`const-hex`), and `utf8_from_string`, dropping the direct `serde_json` dependency from `varcurl-proto`.

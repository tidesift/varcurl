# Changelog

All notable changes to this crate are documented here. The project follows semantic versioning;
before 1.0, a minor bump (0.x to 0.y) signals a breaking change.

New entries go under `## Unreleased`. A release renames that section to `## X.Y.Z (YYYY-MM-DD)` and
opens a new, empty `## Unreleased` above it. `ci/changelog.sh` checks this structure on every pull
request, and `release.yml` publishes the released section as the GitHub Release notes.

## Unreleased

### Added

- Initialize the three-crate `varcurl` workspace (`varcurl-types`, `varcurl-proto`, `varcurl`) and CI workflows.
- Implement Layer 0 `varcurl-types` (`no_std` core + independent `alloc` and `std` tiers, `#![forbid(unsafe_code)]`, `serde` and `strict-serde`) covering all Variational Omni OpenAPI 3.1.0 `/v1` schemas (`market`, `account`, `order`, `fill`, `error`, `Page`, `Decimal`, `PricePrecision`) and public `/metadata/v2/stats` models (`stats`), with OpenAPI and live-captured `strict-serde` fixture tests.

### Changed

- Adopt `vitrina` (`0.1`) across `varcurl-types` (preserving pure `no_std` core builds with `uuid_1` and independent `alloc`/`std` tiers) to derive constructors, getters, builders, `as_str`/`Display`, and enum helpers (`is_*`, `unwrap_*`, `try_unwrap_*`), dropping `is_variant`, `unwrap`, and `try_unwrap` from the workspace `derive_more` features.
- Replace inline string storage across `varcurl-types` with native `packvec` (`0.1.1`) `Utf8Bytes` (using `packvec`'s built-in `vitrina` feature), re-export `Utf8Bytes` at the crate root, add `from_static` on string value newtypes, and enable `TryFrom<Utf8Bytes>` on `Decimal` and closed string enums in pure `no_std` builds.
- `try_unwrap_*` enum helpers now return `Result<T, Self>` (`vitrina` convention) instead of `derive_more::TryUnwrapError<Self>`.
- Refresh crate README badge headers across `README.md`, `varcurl/README.md`, `varcurl-types/README.md`, and `varcurl-proto/README.md` with the 6-badge flat-square layout in the Variational Omni Void Navy + Electric Cyan palette.

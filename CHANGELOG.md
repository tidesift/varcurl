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

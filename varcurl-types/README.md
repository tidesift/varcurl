# varcurl-types

Pure `no_std` wire data models and `serde` codecs for the Variational (Omni) API — zero HTTP
transport, I/O runtime, or cryptographic dependencies.

## Feature flags

| Feature | Default | Enables |
|---------|:-------:|---------|
| `std` | yes | Standard library support |
| `alloc` | | Heap allocation support without `std` |
| `serde` | | `serde` serialization and deserialization |
| `strict-serde` | | `serde` + rejects unknown fields and unknown open-enum variants |

## License

Dual-licensed under MIT or Apache-2.0.

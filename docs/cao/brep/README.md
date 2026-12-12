# BREP

The `brep` Cargo feature is included in `cad`. It exposes a placeholder
[module](../../../src/cao/brep/mod.rs): both reading and writing return
`ExchangeError::Unsupported`. The shared API and CLI recognize the format but cannot convert it yet.

See [Cargo features](../../FEATURES.md) for profile details.

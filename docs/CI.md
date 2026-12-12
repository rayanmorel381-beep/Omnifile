# Continuous integration

The [GitHub Actions workflow](../.github/workflows/ci.yml) runs on pushes to
main, pull requests and manual dispatches. The [target inventory](../.github/targets.json)
mirrors the regular SciForge compilation matrix; each target gets its own job.
Cross-target jobs build the Rust library and type-check the CLI. The matrix
includes Linux, Windows, Apple platforms, Android (including ARMv7), FreeBSD,
Fuchsia, OpenHarmony, UEFI and WebAssembly. Tier 3 targets without a shipped
standard library build it from Rust source using nightly.

Native Linux x86-64/ARM64, Windows x86-64 and macOS Intel/Apple Silicon jobs
also link the CLI and run tests. A cross-target build is not a runtime test:
for example, building for WebAssembly or UEFI does not make the browser server
or filesystem APIs available there. The OCR regression test performs actual
recognition only when Poppler and the Tesseract English pack are installed.

SciForge keeps the bare-metal targets in a separate configuration. They are
not in this workflow because Omnifile currently depends on Rust's standard
library. See the [Rust target support levels](https://doc.rust-lang.org/rustc/platform-support.html).
This workflow does not publish packages or releases.

~~~sh
cargo test --locked --all-features
cargo build --locked --all-features --lib --target aarch64-linux-android
cargo check --locked --all-features --bin omnifile --target aarch64-linux-android
~~~

## Cargo target flags

Cargo's all-targets option selects the library, binaries, tests, examples and
benches for a particular platform. Select the platform with --target, e.g.:

~~~sh
cargo check --locked --all-features --all-targets --target aarch64-linux-android
~~~

For every platform, use the workflow matrix rather than omitting --target.
The inventory identifies triples whose standard library must be built from
source with nightly.

[Cargo check flags](https://doc.rust-lang.org/cargo/commands/cargo-check.html)

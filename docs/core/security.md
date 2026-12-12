# Security and robustness notes

This page summarizes the main robustness properties of Omnifile from a reviewer’s perspective.

## Threat model

Inputs should be treated as **untrusted**.
The library is expected to reject malformed content and to bound work using explicit parser limits.

## Defensive controls

- explicit `*Limits` structs per format
- default caps on nesting, node count, string/scalar length, and collection size
- separate strict-validation entry points for stronger checks
- unified error reporting with source context
- no external dependencies in `Cargo.toml`

## Review hotspots

If auditing for robustness, inspect these files first:

- `src/core/omni/parser.rs`
- `src/core/omni/writter.rs`
- `src/desktop/json/parser.rs`
- `src/desktop/yaml/parser.rs`
- `src/desktop/xml/parser.rs`
- `src/desktop/html/parser.rs`
- `src/desktop/toml/parser.rs`

## Practical guidance

For hostile or very large input, prefer:

- `parse_bytes(...)` over implicit text conversions when the source may be binary
- custom `*Limits` values for narrower bounds
- `strict_validate(...)` before accepting content into a trusted pipeline
- `analyze(...)` when you want warnings about lossy or deep structures

## Important limitation

Omnifile is a parser/conversion library, not a sandbox.
It helps bound parser behavior, but it does not isolate the process from the OS or provide capability-based execution controls.

The local browser server binds to loopback. Its PDF endpoint checks the
request origin and requires a binary payload within 16 MiB. Rust does not fetch
image URLs; the browser can optionally load linked HTTPS images without cookies
or a referrer. Untrusted files still require parser limits and process isolation
appropriate to the calling application.

See [feature profiles](../FEATURES.md) and [the browser runtime](../BROWSER_RUNTIME.md).

PDF text conversion invokes local Poppler and Tesseract processes with input,
output and time limits. It does not upload documents. For structural-only checks
that never launch these tools, use `validate_bytes` or `parse_pdf`. See [OCR](ocr.md).

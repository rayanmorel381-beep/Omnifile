# Omnifile Audit Guide

This document is intended for **reviewers, maintainers, and security auditors**.
It summarizes the repository’s trust boundaries, public contracts, safety controls, determinism expectations, and verification workflow.

---

## 1. Scope

Omnifile is a **local Rust library and binary** for parsing, validating, normalizing, rendering, and converting the following formats:

- CSV
- HTML
- INI
- JSON
- Markdown
- PDF
- TOML
- XML
- YAML

### In scope

- parser behavior and failure modes
- strict validation behavior
- resource-limiting controls
- conversion behavior through `OmniValue`
- error reporting and diagnostics
- deterministic output / normalization paths

### Out of scope

- full semantic fidelity for presentation-oriented or lossy formats
- network services or remote protocol handling
- sandboxing or OS-level isolation

---

## 2. Supply-chain and language posture

| Property | Status |
|---|---|
| Rust edition | `2024` |
| External Cargo dependencies | **None** |
| `unsafe` in `src/` | **None detected** |
| Main public facade | `omnifile::api` |

Primary evidence points:

- `Cargo.toml`
- `src/lib.rs`
- `src/api.rs`
- `src/core/omni/parser.rs`
- `src/core/omni/writter.rs`

---

## 3. Review entry points

A practical audit review can start with these files:

| File | Why it matters |
|---|---|
| `src/lib.rs` | crate structure and public surface layout |
| `src/api.rs` | canonical public API exports |
| `src/core/omni/parser.rs` | format-neutral parse / validate / analyze / convert flow |
| `src/core/omni/writter.rs` | rendering and normalization behavior |
| `src/core/omni/value.rs` | shared in-memory representation |
| `src/core/omni/errors.rs` | unified error and context reporting |
| `src/<family>/<format>/parser.rs` | format-specific parser rules and limits |
| `tests/` | regression and behavior verification |

---

## 4. Public behavior contracts

### 4.1 Parsing

- `parse(...)` and `parse_bytes(...)` convert an input into `OmniValue`.
- Format-specific `parse_*` helpers parse into the native format value types.
- `parse_max_depth(...)` allows a temporary depth override for formats where nesting is relevant.

### 4.2 Validation

| Function | Contract |
|---|---|
| `validate(...)` | Fast syntax / structure validation |
| `strict_validate(...)` | Stronger validation with extra semantic checks |
| `analyze(...)` | Returns `AnalysisReport` with warnings and structural metrics |

`strict_validate` is intentionally **stricter** than `validate`; it is not a synonym.

### 4.3 Conversion

- Conversions pass through `OmniValue`.
- This enables a uniform API across formats.
- It also means some conversions are **lossy by design** when the source and target models differ.

---

## 5. Lossiness and determinism

### Lossy or presentation-oriented formats

The following formats may lose structure or presentation details during conversion:

- **CSV** — tabular model; nested structures may be flattened or stringified
- **INI** — section/key model; arrays and null-like values may be stringified
- **Markdown** — presentation-oriented; machine structure may collapse to text
- **PDF** — text extraction and rendering are inherently lossy

The `analyze(...)` API emits warnings for these cases via `AnalysisReport.warnings`.

### Determinism

Normalization and rendering paths aim to be deterministic for stable output and testing.
Auditors should review:

- `normalize(...)`
- `normalize_bytes(...)`
- `format_content(...)`
- `src/core/omni/writter.rs`

---

## 6. Resource-limiting controls

All parsers expose a limits type with safe defaults.
These are the primary controls against pathological or adversarial inputs.

| Format | Key limits |
|---|---|
| CSV | rows, columns, field length, node count |
| HTML | depth, node count, attribute count, attribute value length |
| INI | sections, keys per section, key length, value length |
| JSON | depth, string length, array/object size, node count, duplicate-key policy |
| Markdown | depth, line length, list length, node count |
| PDF | object count; reader stream, layout and text limits; separate [OCR budgets](core/ocr.md) |
| TOML | depth, key length, string length, array/table size, node count |
| XML | depth, node count, attribute count, attribute value length |
| YAML | depth, scalar length, sequence/mapping size, node count |

Recommended audit check:

1. confirm a parser has a `DEFAULT_*_LIMITS` constant
2. confirm the parser increments counters before unbounded recursion or accumulation
3. confirm strict validation does not bypass the normal limit checks

---

## 7. Error model

All format-neutral operations return `ConvertError`.

The error model separates:

- parse failures
- structure violations
- unsupported conversions

`ErrorContext` adds:

- byte offset
- line / column
- optional source snippet
- optional format label

This makes failures easier to inspect during testing and auditing.

---

## 8. Traceability matrix

A reviewer should be able to map each high-level promise to concrete code and tests.

| Concern | Primary implementation files | Evidence tests |
|---|---|---|
| Public API contract | `src/api.rs` | `tests/core_api.rs` |
| Format routing and conversion | `src/core/omni/codec.rs` and `parser.rs` | `tests/core_api.rs`, `tests/conversion.rs` |
| Shared value model | `src/core/omni/value.rs` | `tests/conversion.rs` |
| Shared error reporting | `src/core/omni/errors.rs` | `tests/core_api.rs` |
| CSV limits and strict checks | `src/desktop/csv/parser.rs` | `tests/csv.rs`, `tests/core_api.rs` |
| JSON duplicate-key behavior | `src/desktop/json/parser.rs` | `tests/json.rs`, `tests/core_api.rs` |
| Markdown structure checks | `src/desktop/markdown/parser.rs`, `src/desktop/markdown/inline.rs` | `tests/markdown.rs`, `tests/core_api.rs` |
| XML strict validation | `src/desktop/xml/parser.rs` | `tests/xml.rs`, `tests/core_api.rs` |
| YAML indentation and duplicate checks | `src/desktop/yaml/parser.rs`, `src/desktop/yaml/scalar.rs` | `tests/yaml.rs`, `tests/core_api.rs` |

This matrix gives auditors a direct reading path from a claim to the exact files that implement and verify it.

## 9. Verification workflow

Recommended audit commands:

```sh
cargo fmt --check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo doc --no-deps
cargo rustdoc --lib -- -W missing-docs
```

Additional inspection commands:

```sh
cargo tree
rg "unsafe" src
rg "pub fn" src/core src/*/parser.rs
```

Evidence to review:

- all integration tests under `tests/`
- strict-validation regressions for JSON/YAML/CSV/XML/Markdown
- normalization and conversion stability tests

---

### Reproducible full verification command

The repository has also been exercised with the combined command below:

```sh
cargo rustdoc --lib -- -W missing-docs && \
cargo fmt && \
cargo test && \
cargo clippy --all-targets --all-features -- -D warnings && \
cargo doc --no-deps
```

For audit work, this gives one reproducible checkpoint covering documentation, tests, linting, and generated API docs.

### PDF and local browser acceptance

Verify binary PDF import and export with the default desktop profile and
the named full profile. Exercise the loopback route with a
Markdown table, symbols, a supplied image, and a missing image. Reopen the
PDF and inspect the page layout and embedded image count. Request OCR separately where the installed language data is known.

## 10. Known limitations / non-goals

- Omnifile is not a full browser-grade HTML engine.
- The PDF parser is intentionally lightweight and does not aim to implement the full PDF specification.
- Conversion fidelity depends on the overlap between source and target data models.
- Presentation-focused formats may require textual fallbacks.

---

## 11. Auditor checklist

- [ ] `Cargo.toml` contains no external dependencies
- [ ] public API is centralized in `src/api.rs`
- [ ] all parser modules define explicit limits
- [ ] strict validation adds checks beyond basic validation
- [ ] error paths carry line/column/snippet context where possible
- [ ] conversion lossiness is documented and surfaced via warnings
- [ ] integration tests cover each supported format

If all items above are satisfied, the repository is in a good state for a focused code and behavior audit.

See also [Cargo feature profiles](FEATURES.md) and [the browser runtime](BROWSER_RUNTIME.md).

### Codec caveats

The known GLB geometry regression is tracked by `tests/geometry_exports.rs`;
do not treat the current GLB geometry path as safe validation for malformed
input. Archive metadata inspection does not verify decoded member CRCs.
The all-page OCR test runs the local recognition exercise when Poppler and
the Tesseract English pack are available; a cross-compile is not OCR evidence.

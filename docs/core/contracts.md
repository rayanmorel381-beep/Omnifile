# Core contracts and invariants

This page documents the intended behavioral contracts of the `omnifile::api` facade.
It is written for maintainers and auditors who want a compact, reviewable statement of expected behavior.

## 1. Facade contract

`omnifile::api` is the **single recommended public entry point**.
It re-exports the types and helpers needed for normal library use.

Contract:

- crate users should not need to import internal implementation modules
- public API names should remain uniform and format-neutral where practical
- format-specific functions should follow the `parse_*` / `validate_*` naming family

## 2. `Format` contract

`Format` is the authoritative selector for all format-neutral operations.

Invariants:

- `Format::ALL` contains every supported format exactly once
- `as_str()` returns the canonical lowercase name
- `from_extension()` and `from_path()` are best-effort detection helpers
- `is_binary()` is `true` only for `Pdf`

## 3. Parse and validation contract

### `parse`

- accepts textual input (`&str`)
- returns `Result<OmniValue, ConvertError>`
- should fail with a parse error when the selected format cannot interpret the input

### `parse_bytes`

- accepts raw bytes
- is the preferred entry point for binary or mixed-input workflows

### `validate`

- performs syntax / structure validation
- does not promise stronger semantic checks such as duplicate detection

### `strict_validate`

- is intentionally stronger than `validate`
- may reject inputs that basic `validate` accepts
- exists to catch higher-level issues such as duplicates or stricter formatting violations

## 4. `AnalysisReport` contract

`analyze(...)` reports:

- whether basic validation succeeded
- whether strict validation succeeded
- the parsed root kind, when available
- size / depth / node-count metrics
- warnings for lossy or risky situations

Warnings are advisory and are intended to make review and conversion outcomes easier to interpret.

## 5. Conversion contract

Most conversions use OmniValue. Markdown-to-PDF uses the native Markdown
tree so it can retain block order, inline styling and image references. PDF
text conversion also attempts local OCR on every page; native byte parsing
and structural validation remain OCR-free.

Implications:

- conversions are uniform across formats
- structurally similar formats preserve more fidelity
- tabular or presentation-oriented formats may lose detail

This is expected behavior, not a bug, when the target format cannot express the source model exactly.

## 6. Rendering and normalization contract

- `render(...)` and `serialize(...)` produce textual output from `OmniValue`
- `normalize(...)` and `format_content(...)` aim for stable, deterministic output
- deterministic output is important for tests, diffs, and audit review

## 7. Error reporting contract

Whenever enough context is available, `ConvertError` should preserve:

- the general error category
- line and column information
- a nearby source snippet
- the related format name

This makes failures inspectable without requiring a debugger.

## 8. Non-goals

The facade does **not** promise:

- perfect round-trip fidelity for every cross-format conversion
- complete preservation of layout/presentation semantics across unlike formats
- a full implementation of every edge case in the PDF or markup ecosystems

These limits should be treated as design boundaries, not hidden behavior.

Format recognition does not enable Cargo features. A disabled PDF route
returns a feature error. PDML is connected to its native codec. Some formats
only have native pass-through or implementation scaffolding; see the
[support matrix](../FORMAT_SUPPORT.md).

See [feature profiles](../FEATURES.md) and [the browser runtime](../BROWSER_RUNTIME.md).

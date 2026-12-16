# Developer Guide

This document is for people who want to **understand, maintain, or extend the codebase**.
It is intentionally more practical than the API reference and more narrative than the audit notes.

---

## 1. Start here if you are new to the repository

If you open the workspace for the first time, read the code in this order:

1. `ReadMe.md` — what the crate is supposed to do
2. `src/lib.rs` — what is public and what is internal
3. `src/api.rs` — the public facade; `src/core/` is internal
4. `src/core/omni/parser.rs` — how all high-level operations are routed
5. one format folder such as `src/desktop/json/` or `src/desktop/html/`
6. `tests/core_api.rs` and `tests/conversion.rs` — executable usage examples

That reading order matches the architecture of the project: **public facade first, implementation details second**.

---

## 2. The big architectural idea

Omnifile does not try to expose nine completely separate public APIs.
Instead it uses one shared intermediate model:

```text
format-specific input -> format parser -> OmniValue -> writer/renderer -> target format
```

This is why `omnifile::api` can expose a small set of reusable functions like:

- `parse`
- `validate`
- `strict_validate`
- `analyze`
- `render`
- `convert`

The format-specific modules are real implementations, but the `core` layer is what makes them feel like one library.

---

## 3. What each top-level source folder is for

### `src/core/`

This is the public facade.

- `api.rs` — re-exports the public surface
- `mod.rs` — facade module wiring and re-export groups

### `src/core/omni/`

This is the shared engine behind the facade.

- `parser.rs` — routes requests by `Format`
- `value.rs` — shared in-memory value model
- `errors.rs` — shared errors, including native format diagnostics
- `writter.rs` — rendering and inspection helpers

### `src/<family>/<format>/`

Each format folder contains the actual implementation for one source/target format.
Most of them follow the same pattern:

- `parser.rs` — parser, limits, validation helpers
- `lexer.rs` — low-level scanning primitives
- `value.rs` — native parsed value representation
- `writer.rs` — serialization
- optional helper modules for tricky subproblems

This consistent layout is one of the easiest ways to understand the workspace.

---

## 4. How to trace a behavior through the code

Suppose you want to understand why `convert(Format::Json, Format::Yaml, input)` behaves a certain way.

A good path is:

1. find the public function in `src/core/omni/parser.rs`
2. see how it delegates to `parse_bytes` / `write_omni`
3. inspect `src/desktop/json/parser.rs`
4. inspect `src/desktop/yaml/writer.rs`
5. check `tests/conversion.rs` for the intended behavior

This same approach works for nearly every feature in the crate.

---

## 5. Where validation rules live

There are two validation layers in this project.

### Basic validation

Basic validation lives mainly in each format's parser and answers:

> “Can this be parsed structurally?”

### Strict validation

Strict validation adds stronger semantic checks.
Depending on the format, these checks may live in:

- the parser itself
- helper modules
- `lints.rs`

Examples already covered by tests include:

- duplicate JSON keys
- duplicate YAML keys
- inconsistent CSV column counts
- invalid XML comment bodies
- non-sequential Markdown ordered lists

---

## 6. Where to look when something fails

### Parse failure with line/column info

Start with:

- `src/core/omni/errors.rs`
- the relevant parser function in `parser.rs`

### Wrong conversion output

Start with:

- `src/core/omni/parser.rs`
- `src/core/omni/value.rs`
- the target format's `writer.rs`

### Strange formatting or normalization output

Start with:

- `src/core/omni/writter.rs`
- `format_content`, `normalize`, or `write_omni`
- the specific format writer implementation

---

## 7. How to add a new format

If you ever want to extend the crate with another format, follow the existing pattern.

### Minimum pieces to add

1. a new `src/<family>/<format>/` folder
2. Reuse an existing error type or declare native diagnostics in `src/core/omni/errors.rs`.
3. `value.rs`
4. `parser.rs`
5. `writer.rs`
6. optional `lexer.rs` or helper files
7. integration tests in `tests/<format>.rs`
8. re-exports in `src/api.rs`
9. native codec routing in `src/core/omni/codec.rs` and any cross-format policy in `src/core/omni/parser.rs`

### Design rule to keep

Do **not** let new format-specific details leak into the public facade unnecessarily.
Keep the common user experience centered on:

- `Format`
- `OmniValue`
- `ConvertError`
- the shared parse/validate/convert/render flow

---

## 8. The role of the tests

The test suite is not just there to catch regressions; it is also one of the best explanations of intended behavior.

The most important files are:

- `tests/core_api.rs` — high-level facade usage
- `tests/conversion.rs` — cross-format expectations
- `tests/json.rs`, `tests/xml.rs`, etc. — format-specific guarantees

If documentation and code ever seem to disagree, check the tests: they are the most concrete statement of the current contract.

---

## 9. Common design trade-offs in this repository

The code consistently prefers:

- no external dependencies
- explicit resource limits
- deterministic output where possible
- a small public surface
- safe and understandable behavior over maximum spec coverage

That means some formats are deliberately simplified:

- PDF is lightweight, not exhaustive
- Markdown is parsed as structured content, not as a full renderer
- CSV and INI are narrow models and can be lossy for nested data

These are intentional trade-offs, not oversights.

---

## 10. Verification commands used by maintainers

When changing parser or documentation behavior, the workspace is typically verified with:

```sh
cargo fmt
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo doc --no-deps
```

These checks confirm that:

- the code still compiles cleanly
- the public API still behaves as expected
- clippy is satisfied under strict warning settings
- rustdoc and doctests remain valid

---

### Verify optional paths in separate builds

Check default, desktop and full. A separate explicit OCR run verifies the
local tools and installed languages.
For browser changes, verify the live Rust endpoint and standalone fallback.
Plain text extraction alone does not establish PDF fidelity: reopen an export
and look at a page with a table and an embedded image.

## 11. Final advice for contributors

If you only remember three things, remember these:

1. **Start from `src/core/`**, not from a random parser file.
2. **Use the tests as executable documentation.**
3. **Think in terms of `OmniValue` as the central bridge between formats.**

That mental model makes the whole codebase much easier to reason about.

See also [Cargo feature profiles](FEATURES.md) and [the browser runtime](BROWSER_RUNTIME.md).

Keep the [support matrix](FORMAT_SUPPORT.md) and the corresponding format guide
in sync. An alias or a native pass-through is not a reason to document full conversion.

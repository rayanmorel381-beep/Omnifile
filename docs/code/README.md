# Source code

Omnifile parses source with the shared Tree-sitter adapter in
[Omni](../../src/core/omni/sitter/). The language folders own their grammars
and, where available, their Analyzer mappers. Use the same public API as for
other formats: parse, validate, describe, render and convert.

Enable `code` for all 14 languages; enable one language feature for a smaller
build (for example, `cargo check --lib --features rust`). Each language
feature selects its grammar and the shared adapter; there is no separate
adapter feature. The desktop default does not enable these dependencies. Code features compile C grammars, so
cross-compilation requires a C compiler and sysroot for the Rust target.
The native CI jobs test all features; the broad cross-target matrix keeps
the Rust-only feature set.

| Feature | Extensions (short list) | Syntax |
|---|---|---|
| c | .c | C translation units |
| cobol | .cbl, .cob, .cpy | COBOL as accepted by the Arborium grammar |
| cpp | .cpp, .cc, .cxx, .hpp | C++ declarations, templates and expressions |
| cuda | .cu, .cuh | CUDA C++ including kernel launches |
| java | .java | Java declarations and statements |
| javascript | .js, .jsx, .mjs, .cjs | ECMAScript and JSX |
| opencl | .cl | OpenCL C kernels and qualifiers |
| python | .py, .pyi | Python as accepted by the grammar |
| ruby | .rb | Ruby declarations and statements |
| rust | .rs | Rust items, expressions and macro syntax |
| sql | .sql | SQL as accepted by the Sequel grammar |
| swift | .swift | Swift declarations and expressions |
| tsql | .tsql | Transact-SQL, including SQL Server syntax |
| typescript | .ts, .tsx, .mts, .cts | Separate TypeScript and TSX grammars |

Use an explicit format for ambiguous extensions, e.g. `Format::Tsql` for
a SQL Server script named `query.sql`, or `Format::C` / `Format::Cpp` for
a `.h` header. Build the matching feature; extension recognition does not
enable a codec. Only syntax is checked: no compiler, SQL server, interpreter,
includes, or code execution are involved.

## Omni representation

`language` is the canonical format name and `source` is the exact UTF-8 input,
including comments, Unicode and line endings. `nodes` is a preorder list of
concrete syntax nodes. Each records `kind`, `named`, and start/end **byte offsets**
(end exclusive). A non-root node's `parent` is a zero-based list index;
`field`, when present, is its grammatical role. Whitespace not represented
as a node is preserved in `source`.

The adapter emits native Omni values directly. Every language attaches an
analysis with a normalized AST, token spans
(including trivia), partition boundaries and symbols. Syntax-driven
references, calls and imports are included when recognized; this is not
a semantic checker or a cross-file resolver. Rust, Java, JavaScript, C++ and
Python retain their native fallback analysis. TypeScript has its own rules
and selects a separate grammar for TSX.

Each language directory owns its grammar and the roles named in
[implementation](implementation.md). The common AST, lexer and symbol extractor live directly in
`src/core/omni/ast.rs`, `src/core/omni/lexer.rs` and `src/core/omni/symbols.rs`.
The Tree-sitter adapter stays in `src/core/omni/sitter/`.

```rust
use omnifile::api::{convert_str, Format};

let source = "fn sum(a: i32, b: i32) -> i32 { a + b }\n";
let json = convert_str(source, Format::Rust, Format::Json)?;
assert_eq!(convert_str(&json, Format::Json, Format::Rust)?, source);
# Ok::<(), omnifile::api::ConvertError>(())
```

Rendering uses `source`, not a generated reconstruction from `nodes`. The output
grammar is validated again and a document declaring another language is
rejected: this is source exchange, not transpilation or pretty-printing.
The parser accepts UTF-8 input up to 8 MiB, 200,000 syntax nodes and depth 128.

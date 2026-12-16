# Code implementation

Each enabled language lives in src/code/<language>/.

- grammar.rs selects the grammar. TypeScript also selects TSX when requested.
- parser.rs drives the language parser or the language's projection from the
  concrete syntax tree. The original C++, Java, JavaScript, Python and Rust
  modules keep analysis.rs to combine their native parser with the CST.
- lexer.rs classifies tokens and preserves source spans. Format-specific keyword,
  identifier and literal rules take precedence over common punctuation rules.
- ast.rs defines or maps the language AST. sitter_mapper.rs adapts the
  concrete tree to its AST and partitions.
- partitioner.rs recognizes the language's own blocks, functions and other
  structural boundaries.
- symbols.rs classifies declaration names and kinds using the grammar's named
  nodes and fields. It does not resolve imported files or run code.

Shared AST normalization, tokenization and symbol extraction live directly
in src/core/omni/ast.rs, src/core/omni/lexer.rs and src/core/omni/symbols.rs.
The adapter and supporting types remain in src/core/omni/sitter/.
The API returns
both a flat concrete tree with byte offsets and an analysis object. The
concrete tree preserves the grammar's full structure. The generic nested AST
projection stops at depth 32; a stopped subtree is represented by its kind,
range and original source text, and is still present in the concrete tree.

No language code is placed in mod.rs. The common parser validates one
concrete tree before passing it on to language-specific analysis.

# TXT (plain text)

The `txt` feature is part of `desktop`. The native library and CLI recognize
`.txt` as plain UTF-8. Input is validated as UTF-8 and stored as one string,
without removing spaces or changing line endings. There is no lexer because
plain text does not define tokens.

~~~sh
OMNIFILE_NO_BROWSER=1 cargo run -- input.txt txt json
OMNIFILE_NO_BROWSER=1 cargo run -- input.md markdown txt > output.txt
~~~

In Rust, pass `Format::Txt` to the [format-neutral API](../../core/api.md).
Converting TXT to TXT preserves the original valid UTF-8 bytes. Markdown
exports its text content; tabular data exports as delimited text.

Implementation: [TXT codec](../../../src/desktop/txt/codec.rs).

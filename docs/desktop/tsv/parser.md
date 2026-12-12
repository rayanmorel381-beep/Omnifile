# TSV

The TSV reader takes UTF-8, accepts an optional BOM and LF or CRLF line endings,
and interprets the first line as unique, nonempty column names. It preserves empty
cells, including trailing empty cells, and rejects irregular rows. Cell text does
not interpret quotes. Tabs and line breaks cannot be embedded in a cell.

Use `omnifile::api::{parse_tsv, validate_tsv, write_tsv}` or select `tsv`
as the input/output format in the CLI.

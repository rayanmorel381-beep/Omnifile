# TSV

The TSV codec reads and writes UTF-8 tab-separated data with a header and
rectangular rows. Input may start with a UTF-8 BOM and use LF or CRLF;
output uses LF. Cells remain text and are not interpreted as formulas.
A field containing a tab or line break cannot be written in this unquoted format.
Input is capped at 8 MiB, 1,024 columns and 250,000 data cells.

Use the shared conversion API for TSV to JSON or CSV. JSON arrays of records
with equal keys can be written as TSV.

[TSV registration](https://www.iana.org/assignments/media-types/text/tab-separated-values)
· [Parser](../../../src/desktop/tsv/parser.rs) · [Writer](../../../src/desktop/tsv/writer.rs)

# ZIP packages

The `zip` feature exposes the native [ZIP module](../../../src/desktop/zip/mod.rs);
ZIP is not a standalone variant in `api::Format`. DOCX, ODT, ODS, XLSX and 3MF
reuse this package layer.

- `ZipArchive::open` checks the central directory and local member boundaries.
  It accepts archives up to 256 MiB and at most 16,384 members.
- `ZipArchive::entries` lists metadata without decompression.
- `ZipEntry::deflate_info(max_bytes)` inspects DEFLATE block structure and
  output size without inflating the payload or verifying decoded CRC.
- `ZipArchive::read(name, max_bytes)` returns a bounded in-memory member and
  checks its decoded byte count and CRC for stored and DEFLATE entries.
- `write_stored_zip` and `write_deflated_zip` make ZIP packages from named
  byte slices. DEFLATE is shared with the other codecs, not duplicated in ZIP.

ZIP64 and split archives are unsupported. Opening an archive does not extract
files to disk. See [DEFLATE details](deflate.md) and [shared codec boundaries](../../FEATURES.md).

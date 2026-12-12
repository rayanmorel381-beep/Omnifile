# ZIP and shared DEFLATE

`core/omni/compression/compress.rs` encodes DEFLATE when it reduces the size.
`decompress.rs` reconstructs the bytes within the requested limit.
`reader.rs` scans the [DEFLATE](https://www.rfc-editor.org/rfc/rfc1951)
structure without constructing the payload when used for inspection.

Use `ZipArchive::open` and `ZipEntry::compressed_data` to access a member
without inflating it. `ZipEntry::deflate_info` additionally counts its stored,
fixed-Huffman and dynamic-Huffman blocks and its logical output size. Inspection
does not verify the payload CRC. `ZipArchive::read` decompresses and verifies it.

Use `write_deflated_zip` for selective compression or `write_stored_zip` to
force every member to remain stored.

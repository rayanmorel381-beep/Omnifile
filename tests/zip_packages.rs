#![cfg(feature = "zip")]

use omnifile::desktop::zip::{ZipArchive, write_stored_zip};

#[test]
fn stored_members_keep_order_sizes_and_crc() {
    let data = write_stored_zip(&[("mimetype", b"text/foo"), ("dir/é.xml", b"bonjour")]).unwrap();
    let arc = ZipArchive::open(&data).unwrap();
    assert_eq!(arc.entries()[0].name, "mimetype");
    assert_eq!(arc.read("dir/é.xml", 7).unwrap(), b"bonjour");
    assert!(arc.read("dir/é.xml", 6).is_err());
    assert!(arc.read("missing", 99).is_err());
    let mut bad = data;
    bad[38] ^= 0x20;
    assert!(ZipArchive::open(&bad).unwrap().read("mimetype", 8).is_err());
}

#[test]
fn deflated_members_can_be_inspected_without_inflating() {
    use omnifile::desktop::zip::{Compression, write_deflated_zip};

    let text = "A repeated UTF-8 sentence: été.\n".repeat(4096);
    let archive = write_deflated_zip(&[("text.txt", text.as_bytes()), ("tiny", b"x")]).unwrap();
    let zip = ZipArchive::open(&archive).unwrap();
    let entry = &zip.entries()[0];
    assert_eq!(entry.compression, Compression::Deflated);
    let report = entry.deflate_info(text.len()).unwrap();
    assert_eq!(report.fixed_blocks, 1);
    assert_eq!(report.uncompressed_bytes, text.len());
    assert_eq!(report.compressed_bytes, entry.compressed_data().len());
    assert!(report.compressed_bytes < text.len() / 4);
    assert!(entry.deflate_info(text.len() - 1).is_err());
    assert_eq!(zip.entries()[1].compression, Compression::Stored);
    assert_eq!(zip.read("text.txt", text.len()).unwrap(), text.as_bytes());
}

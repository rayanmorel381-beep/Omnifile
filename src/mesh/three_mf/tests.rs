use super::{read, write};
use crate::desktop::zip::{Compression, ZipArchive, write_deflated_zip};

#[test]
fn reads_a_deflated_part_with_a_size_limit_and_preserves_package() {
    let types = b"<Types/>";
    let model = b"<model>some vertex data</model>".repeat(100);
    let bytes = write_deflated_zip(&[
        ("[Content_Types].xml", types.as_slice()),
        ("3D/3dmodel.model", model.as_slice()),
    ])
    .unwrap();
    let zip = ZipArchive::open(&bytes).unwrap();
    assert_eq!(zip.entries()[1].compression, Compression::Deflated);
    let doc = read(&bytes).unwrap();
    assert!(doc.read_part("3D/3dmodel.model", model.len() - 1).is_err());
    assert_eq!(
        doc.read_part("/3D/3dmodel.model", model.len()).unwrap(),
        model
    );
    assert_eq!(write(&doc).unwrap(), bytes);
    assert!(read(b"PK").is_err());
}

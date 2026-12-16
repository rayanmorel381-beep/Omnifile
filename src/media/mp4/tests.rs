use super::{parse_omni, write_omni};
use crate::api::OmniValue as V;

fn atom(kind: &[u8; 4], bytes: &[u8]) -> Vec<u8> {
    let mut result = ((8 + bytes.len()) as u32).to_be_bytes().to_vec();
    result.extend_from_slice(kind);
    result.extend_from_slice(bytes);
    result
}

fn table(kind: &[u8; 4], fields: &[u32]) -> Vec<u8> {
    atom(
        kind,
        &fields
            .iter()
            .flat_map(|x| x.to_be_bytes())
            .collect::<Vec<_>>(),
    )
}

fn wrap(kind: &[u8; 4], children: &[Vec<u8>]) -> Vec<u8> {
    atom(kind, &children.concat())
}

fn fixture(chunk_size: u32) -> Vec<u8> {
    fixture_with_offsets(chunk_size, 1, |start| table(b"stco", &[0, 1, start]))
}

fn fixture_with_offsets(
    chunk_size: u32,
    chunks: u32,
    offsets: impl FnOnce(u32) -> Vec<u8>,
) -> Vec<u8> {
    let ftyp = atom(b"ftyp", b"isom\0\0\0\0isom");
    let payload = atom(b"mdat", &[0xaa, 0xbb, 0xcc, 0xdd]);
    let mut stsd = vec![0, 0, 0, 0, 0, 0, 0, 1];
    stsd.extend(atom(b"mp4v", &[0, 0, 0, 0, 0, 0, 0, 1]));
    let stbl = wrap(
        b"stbl",
        &[
            atom(b"stsd", &stsd),
            table(b"stts", &[0, 1, chunks, 1000 / chunks]),
            table(b"stsz", &[0, chunk_size, chunks]),
            table(b"stsc", &[0, 1, 1, 1, 1]),
            offsets((ftyp.len() + 8) as u32),
        ],
    );
    let mut dref = vec![0, 0, 0, 0, 0, 0, 0, 1];
    dref.extend(table(b"url ", &[1]));
    let minf = wrap(b"minf", &[wrap(b"dinf", &[atom(b"dref", &dref)]), stbl]);
    let mdia = wrap(
        b"mdia",
        &[
            table(b"mdhd", &[0, 0, 0, 1000, 1000]),
            atom(b"hdlr", b"\0\0\0\0\0\0\0\0vide"),
            minf,
        ],
    );
    let movie = wrap(
        b"moov",
        &[wrap(b"trak", &[table(b"tkhd", &[0, 0, 0, 1]), mdia])],
    );
    [ftyp, payload, movie].concat()
}

pub(super) fn put_movie_first(value: &mut V) {
    if let V::Map(fields) = value
        && let Some(V::Array(boxes)) = fields
            .iter_mut()
            .find(|entry| entry.0 == "boxes")
            .map(|entry| &mut entry.1)
    {
        let at = boxes
            .iter()
            .position(|v| {
                super::interchange::field(v, "type").unwrap().as_str() == Some("6d6f6f76")
            })
            .unwrap();
        let movie = boxes.remove(at);
        boxes.insert(1, movie);
        return;
    }
    panic!("expected movie interchange structure");
}

#[test]
fn relocates_moov_and_rebases_stco() {
    let mut original = parse_omni(&fixture(4)).unwrap();
    put_movie_first(&mut original);
    let output = write_omni(&original).unwrap();
    assert_eq!(&output[24..28], b"moov");
    assert_eq!(parse_omni(&output).unwrap(), original);
    let at = output.windows(4).position(|n| n == b"stco").unwrap() + 12;
    let chunk = super::lexer::be32(&output, at).unwrap() as usize;
    assert_eq!(&output[chunk..], &[0xaa, 0xbb, 0xcc, 0xdd]);
}

#[test]
fn rejects_truncated_boxes_fragmented_and_out_of_bounds_chunks() {
    let complete = fixture(4);
    assert!(parse_omni(&complete[..complete.len() - 3]).is_err());
    let fragmented = [complete, atom(b"moof", &[])].concat();
    assert!(parse_omni(&fragmented).is_err());
    assert!(parse_omni(&fixture(5)).is_err());
}

#[test]
fn relocates_two_chunks_with_64_bit_offsets() {
    let input = fixture_with_offsets(2, 2, |start| {
        table(b"co64", &[0, 2, 0, start, 0, start + 2])
    });
    let mut value = parse_omni(&input).unwrap();
    put_movie_first(&mut value);
    let output = write_omni(&value).unwrap();
    assert_eq!(parse_omni(&output).unwrap(), value);
    let table_start = output.windows(4).position(|kind| kind == b"co64").unwrap() + 12;
    let first = super::lexer::be64(&output, table_start).unwrap() as usize;
    let second = super::lexer::be64(&output, table_start + 8).unwrap() as usize;
    assert_eq!(&output[first - 4..first], b"mdat");
    assert_eq!(&output[first..second], &[0xaa, 0xbb]);
    assert_eq!(&output[second..], &[0xcc, 0xdd]);
}

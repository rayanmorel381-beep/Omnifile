use super::ebml::{CLUSTER, element, encode_vint, next, put_uint, vint};
use super::fields::get;
use super::{blocks, parse_omni, write_omni};
use crate::api::OmniValue::{self, Array, Bool, Integer, Map, String as Text};
use std::collections::BTreeSet;

fn map(fields: &[(&str, OmniValue)]) -> OmniValue {
    Map(fields
        .iter()
        .map(|(k, v)| ((*k).into(), v.clone()))
        .collect())
}

fn specimen() -> OmniValue {
    let tracks = Array(vec![map(&[
        ("type", Integer(1)),
        ("number", Integer(127)),
        ("uid", Text(u64::MAX.to_string())),
        ("codec_id", Text("V_MPEG4/ISO/ASP".into())),
        ("codec_private_hex", Text("0000012abf".into())),
        (
            "video",
            map(&[("pixel_width", Integer(32)), ("pixel_height", Integer(24))]),
        ),
    ])]);
    let packets = Array(
        [-5, 0, 40_000, 39_999]
            .iter()
            .map(|&time| {
                map(&[
                    ("track", Integer(127)),
                    ("timestamp_ticks", Integer(time)),
                    ("keyframe", Bool(time == 0)),
                    ("invisible", Bool(false)),
                    ("discardable", Bool(time < 0)),
                    ("payload_hex", Text("ab00fd".into())),
                ])
            })
            .collect(),
    );
    map(&[
        ("container", Text("matroska".into())),
        ("info", map(&[("timestamp_scale_ns", Integer(333_333))])),
        ("tracks", tracks),
        ("packets", packets),
    ])
}

#[test]
fn recreates_timeline_and_encoded_packets() {
    let bytes = write_omni(&specimen()).unwrap();
    let input = specimen();
    let model = parse_omni(&bytes).unwrap();
    let expected = input.as_map().unwrap();
    let actual = model.as_map().unwrap();
    assert_eq!(get(expected, "packets"), get(actual, "packets"));
    let tracks = get(actual, "tracks").unwrap().as_array().unwrap();
    assert_eq!(
        get(tracks[0].as_map().unwrap(), "uid"),
        Some(&Text(u64::MAX.to_string()))
    );
    assert_eq!(parse_omni(&write_omni(&model).unwrap()).unwrap(), model);
}

#[test]
fn rejects_every_truncation_and_invalid_ebml_vint() {
    let bytes = write_omni(&specimen()).unwrap();
    for cut in 0..bytes.len() {
        assert!(parse_omni(&bytes[..cut]).is_err(), "cut {cut}");
    }
    assert!(vint(&mut &[0][..], false).is_err());
    let mut encoded = Vec::new();
    encode_vint(127, &mut encoded).unwrap();
    assert_eq!(encoded, [0x40, 0x7f]);
    let mut source = encoded.as_slice();
    assert_eq!(vint(&mut source, false).unwrap().0, 127);
    assert!(source.is_empty());
}

#[test]
fn rejects_laced_and_unknown_track_blocks() {
    let tracks = BTreeSet::from([1]);
    for body in [[0x81, 0, 0, 0x82, 0], [0x82, 0, 0, 0x80, 0]] {
        let mut cluster = Vec::new();
        put_uint(0xe7, 0, &mut cluster).unwrap();
        element(0xa3, &body, &mut cluster).unwrap();
        assert!(blocks::read(&cluster, &tracks, &mut Vec::new()).is_err());
    }
}

#[test]
fn reads_streaming_segment_header() {
    let bytes = write_omni(&specimen()).unwrap();
    let mut source = bytes.as_slice();
    next(&mut source, false).unwrap();
    let header_len = bytes.len() - source.len();
    let segment = next(&mut source, true).unwrap();
    let mut streaming = bytes[..header_len + 4].to_vec();
    streaming.push(0xff);
    streaming.extend_from_slice(segment.data);
    assert_eq!(parse_omni(&bytes).unwrap(), parse_omni(&streaming).unwrap());
    assert_ne!(segment.id, CLUSTER);
}

#[test]
fn roundtrips_pcm_across_two_clusters() {
    use super::ebml::{EBML, INFO, SEGMENT, TRACKS};
    let mut header = Vec::new();
    element(0x4282, b"matroska", &mut header).unwrap();
    let mut input = Vec::new();
    element(EBML, &header, &mut input).unwrap();

    let mut info = Vec::new();
    put_uint(0x2ad7b1, 1_000_000, &mut info).unwrap();
    element(0x4d80, b"Omnifile", &mut info).unwrap();
    element(0x5741, b"Omnifile", &mut info).unwrap();
    let mut segment = Vec::new();
    element(INFO, &info, &mut segment).unwrap();

    let mut audio = Vec::new();
    element(0xb5, &8000f64.to_be_bytes(), &mut audio).unwrap();
    put_uint(0x9f, 1, &mut audio).unwrap();
    put_uint(0x6264, 16, &mut audio).unwrap();
    let mut track = Vec::new();
    put_uint(0xd7, 1, &mut track).unwrap();
    put_uint(0x73c5, 1, &mut track).unwrap();
    put_uint(0x83, 2, &mut track).unwrap();
    element(0x86, b"A_PCM/INT/LIT", &mut track).unwrap();
    element(0xe1, &audio, &mut track).unwrap();
    let mut tracks = Vec::new();
    element(0xae, &track, &mut tracks).unwrap();
    element(TRACKS, &tracks, &mut segment).unwrap();

    for (time, sample) in [(0, 1i16), (1, -2i16)] {
        let mut cluster = Vec::new();
        put_uint(0xe7, time, &mut cluster).unwrap();
        let mut block = vec![0x81, 0, 0, 0x80];
        block.extend(sample.to_le_bytes().repeat(8));
        element(0xa3, &block, &mut cluster).unwrap();
        element(CLUSTER, &cluster, &mut segment).unwrap();
    }
    element(SEGMENT, &segment, &mut input).unwrap();

    let model = parse_omni(&input).unwrap();
    let packets = get(model.as_map().unwrap(), "packets")
        .unwrap()
        .as_array()
        .unwrap();
    assert_eq!(packets.len(), 2);
    for (index, hex) in ["0100", "feff"].iter().enumerate() {
        let packet = packets[index].as_map().unwrap();
        assert_eq!(get(packet, "timestamp_ticks"), Some(&Integer(index as i64)));
        assert_eq!(get(packet, "payload_hex"), Some(&Text(hex.repeat(8))));
    }
    assert_eq!(parse_omni(&write_omni(&model).unwrap()).unwrap(), model);
}

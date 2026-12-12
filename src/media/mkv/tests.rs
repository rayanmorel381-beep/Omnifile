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
#[ignore = "requires an external MKV fixture and a file destination"]
fn external_fixture_roundtrip() {
    let input = std::env::var_os("OMNIFILE_MKV_SOURCE").unwrap();
    let output = std::env::var_os("OMNIFILE_MKV_DESTINATION").unwrap();
    let model = parse_omni(&std::fs::read(input).unwrap()).unwrap();
    std::fs::write(output, write_omni(&model).unwrap()).unwrap();
}

use super::{parse_omni, parser, read, write, write_omni};
use crate::core::omni::value::OmniValue as Value;

fn frame(header: [u8; 4], length: usize) -> Vec<u8> {
    let mut bytes = vec![0; length];
    bytes[..4].copy_from_slice(&header);
    bytes
}

#[test]
fn parses_vbr_headers_padding_and_reservoir() {
    let mut input = frame([0xff, 0xfb, 0x90, 0x64], 417);
    input[4..6].copy_from_slice(&[0x90, 0x80]);
    input.extend(frame([0xff, 0xfa, 0xa2, 0x64], 523));
    let stream = parser::read(&input).unwrap();
    let first = &stream.frames[0];
    let last = &stream.frames[1];
    assert_eq!(first.header.version, "1");
    assert_eq!(first.header.sample_rate_hz, 44_100);
    assert_eq!(first.header.samples_per_frame, 1152);
    assert_eq!(first.header.mode, "joint_stereo");
    assert_eq!(first.header.channels, 2);
    assert_eq!(first.header.reservoir_offset(first.payload), 289);
    assert_eq!(last.header.bitrate_kbps, 160);
    assert_eq!(last.header.crc_size, 2);
    assert_eq!(write_omni(&parse_omni(&input).unwrap()).unwrap(), input);
}

#[test]
fn parses_mpeg_2_and_2_5_mono() {
    for (bytes, sample_rate, len) in [
        ([0xff, 0xf3, 0x80, 0xc4], 22_050, 208),
        ([0xff, 0xe3, 0x80, 0xc4], 11_025, 417),
    ] {
        let input = frame(bytes, len);
        let stream = parser::read(&input).unwrap();
        let header = stream.frames[0].header;
        assert_eq!(header.sample_rate_hz, sample_rate);
        assert_eq!(header.samples_per_frame, 576);
        assert_eq!(header.side_info_size, 9);
        assert_eq!(header.channels, 1);
    }
}

#[test]
fn preserves_tags_and_does_not_confuse_audio_payload_for_id3v1() {
    let mut input = b"ID3\x04\x00\x10\x00\x00\x00\x00".to_vec();
    input.extend(b"3DI\x04\x00\x10\x00\x00\x00\x00");
    let mut audio = frame([0xff, 0xfb, 0x90, 0x64], 417);
    audio[289..292].copy_from_slice(b"TAG");
    input.extend(audio);
    assert!(parser::read(&input).unwrap().id3v1.is_none());
    let mut tag = vec![0; 128];
    tag[..3].copy_from_slice(b"TAG");
    input.extend(tag);
    assert_eq!(parser::read(&input).unwrap().id3v2.unwrap().len(), 20);
    assert_eq!(parser::read(&input).unwrap().id3v1.unwrap().len(), 128);
    assert_eq!(read(&input).unwrap(), input);
    assert_eq!(write(&input).unwrap(), input);
    assert_eq!(write_omni(&parse_omni(&input).unwrap()).unwrap(), input);
}

#[test]
fn rejects_fake_sync_truncation_and_invalid_documents() {
    assert!(parse_omni(b"ID3").is_err());
    assert!(parse_omni(b"ID3\x04\x00\x00\x80\x00\x00\x00").is_err());
    assert!(parse_omni(b"ID3\x04\x00\x10\x00\x00\x00\x003DI\x04\x00\x00\x00\x00\x00\x00").is_err());
    assert!(parse_omni(&[0xff, 0xe0, 0, 0]).is_err());
    assert!(parse_omni(&[0, 0, 0xff, 0xfb, 0x90, 0x64]).is_err());
    assert!(parse_omni(&frame([0xff, 0xfb, 0x90, 0x64], 416)).is_err());
    assert!(parse_omni(&frame([0xff, 0xfb, 0x00, 0x64], 417)).is_err());
    let mut value = parse_omni(&frame([0xff, 0xfb, 0x90, 0x64], 417)).unwrap();
    let Value::Map(ref mut fields) = value else {
        panic!("expected map")
    };
    let Value::Array(frames) = &mut fields.iter_mut().find(|f| f.0 == "frames").unwrap().1 else {
        panic!("expected frames")
    };
    let Value::Map(parts) = &mut frames[0] else {
        panic!("expected frame parts")
    };
    parts.iter_mut().find(|f| f.0 == "payload_hex").unwrap().1 = Value::String("ff".into());
    assert!(write_omni(&value).is_err());
}

// Optional external-oracle fixtures, generated and independently decoded on Medias.
#[test]
fn external_mp3_roundtrips() {
    let Some(directory) = std::env::var_os("OMNI_MP3_ORACLE_DIR") else {
        return;
    };
    let directory = std::path::PathBuf::from(directory);
    for name in ["mpeg1", "mpeg2", "mpeg25"] {
        let input = std::fs::read(directory.join(format!("{name}.mp3"))).unwrap();
        let value = parse_omni(&input).unwrap();
        let output = write_omni(&value).unwrap();
        assert_eq!(input, output);
        std::fs::write(directory.join(format!("{name}.out.mp3")), output).unwrap();
    }
}

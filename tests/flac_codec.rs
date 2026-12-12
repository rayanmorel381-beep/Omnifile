#![cfg(feature = "flac")]

use omnifile::api::{FlacAudio, Format, convert, decode_flac, write_flac};

#[test]
fn writer_and_reader_preserve_pcm() {
    let samples = (0..9000).flat_map(|x| [16383 - x, x - 16384]).collect();
    let audio = FlacAudio {
        sample_rate: 48000,
        channels: 2,
        bits_per_sample: 16,
        samples,
    };
    let encoded = write_flac(&audio).unwrap();
    assert_eq!(decode_flac(&encoded).unwrap(), audio);
    let json = convert(Format::Flac, Format::Json, &encoded).unwrap();
    let back = convert(Format::Json, Format::Flac, &json).unwrap();
    assert_eq!(decode_flac(&back).unwrap(), audio);
    let mut corrupt = encoded;
    let n = corrupt.len();
    corrupt[n - 1] ^= 0x01;
    assert!(
        decode_flac(&corrupt)
            .unwrap_err()
            .to_string()
            .contains("CRC-16")
    );
}

#[test]
fn constant_subframes_preserve_signed_and_non_byte_aligned_samples() {
    let audio = FlacAudio {
        sample_rate: 11025,
        channels: 1,
        bits_per_sample: 12,
        samples: vec![-17; 40],
    };
    assert_eq!(decode_flac(&write_flac(&audio).unwrap()).unwrap(), audio);
}

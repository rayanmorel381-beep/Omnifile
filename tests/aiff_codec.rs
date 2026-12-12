#![cfg(all(feature = "aiff", feature = "wav"))]

use omnifile::api::{Aiff, Format, convert, parse_aiff, parse_wav, write_aiff};

#[test]
fn signed_aiff_eight_bit_pcm_converts_without_bias_error() {
    let aiff = Aiff {
        channels: 1,
        sample_rate: 44100,
        bits_per_sample: 8,
        pcm: &[0x80, 0, 0x7f],
    };
    let bytes = write_aiff(&aiff).unwrap();
    assert_eq!(parse_aiff(&bytes).unwrap(), aiff);
    let wave = convert(Format::Aiff, Format::Wav, &bytes).unwrap();
    assert_eq!(parse_wav(&wave).unwrap().pcm, &[0, 128, 255]);
    assert_eq!(convert(Format::Wav, Format::Aiff, &wave).unwrap(), bytes);
    assert!(parse_aiff(&bytes[..bytes.len() - 1]).is_err());
}

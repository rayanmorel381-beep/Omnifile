#[cfg(feature = "wav")]
#[test]
fn wav_validates_pcm_and_roundtrips_with_json() {
    use omnifile::api::{Format, Wave, convert, parse_wav, strict_validate_bytes, write_wav};
    let samples = [0u8, 128, 255];
    let wave = Wave {
        channels: 1,
        sample_rate: 8000,
        bits_per_sample: 8,
        pcm: &samples,
    };
    let encoded = write_wav(&wave).unwrap();
    assert_eq!(encoded.last(), Some(&0));
    assert_eq!(parse_wav(&encoded).unwrap(), wave);
    assert!(parse_wav(&encoded[..encoded.len() - 1]).is_err());
    strict_validate_bytes(Format::Wav, &encoded).unwrap();
    let json = convert(Format::Wav, Format::Json, &encoded).unwrap();
    assert_eq!(convert(Format::Json, Format::Wav, &json).unwrap(), encoded);
    assert!(convert(Format::Json, Format::Wav, b"{}").is_err());
}

#[cfg(feature = "flac")]
#[test]
fn flac_inspection_validates_metadata_without_claiming_decode() {
    use omnifile::api::{Format, convert, describe_bytes, inspect_flac};
    let data = (44100u64 << 44) | (1 << 41) | (15 << 36) | 200;
    let mut flac = b"fLaC\x80\0\0\x22".to_vec();
    flac.extend_from_slice(&[0x10, 0, 0x10, 0, 0, 0, 0, 0, 0, 0]);
    flac.extend_from_slice(&data.to_be_bytes());
    flac.extend_from_slice(&[0; 16]);
    assert!(inspect_flac(&flac[..flac.len() - 1]).is_err());
    let info = inspect_flac(&flac).unwrap();
    assert_eq!(info.sample_rate, 44100);
    assert_eq!(info.channels, 2);
    assert_eq!(info.bits_per_sample, 16);
    assert_eq!(info.samples_per_channel, Some(200));
    assert_eq!(
        describe_bytes(Format::Flac, &flac).unwrap()[0],
        "sample_rate=44100"
    );
    assert!(convert(Format::Flac, Format::Wav, &flac).is_err());
}

#[cfg(feature = "tsv")]
#[test]
fn tsv_is_a_native_rectangular_table() {
    use omnifile::api::{Format, convert, strict_validate_bytes};
    let raw = "nom\tvaleur\r\nMax\t42\r\n".as_bytes();
    let json = convert(Format::Tsv, Format::Json, raw).unwrap();
    let back = convert(Format::Json, Format::Tsv, &json).unwrap();
    assert_eq!(back, b"nom\tvaleur\nMax\t42\n");
    assert!(strict_validate_bytes(Format::Tsv, b"x\tx\n1\t2\n").is_err());
    assert!(strict_validate_bytes(Format::Tsv, b"x\ty\n1\n").is_err());
}

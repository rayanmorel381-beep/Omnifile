#![cfg(all(feature = "media", feature = "json"))]

use omnifile::api::{
    Format, Raster, convert, decode_image, describe_bytes, encode_image, format_bytes, parse_bytes,
    strict_validate_bytes,
};

const EXAMPLES: [(Format, &[u8]); 6] = [
    (Format::Aac, include_bytes!("fixtures/media/aac.aac")),
    (Format::M4a, include_bytes!("fixtures/media/audio.m4a")),
    (Format::Mov, include_bytes!("fixtures/media/video.mov")),
    (Format::Ogg, include_bytes!("fixtures/media/audio.ogg")),
    (Format::Opus, include_bytes!("fixtures/media/speech.opus")),
    (Format::Webm, include_bytes!("fixtures/media/video.webm")),
];

#[test]
fn actual_media_files_roundtrip_through_the_public_omni_api() {
    for (format, source) in EXAMPLES {
        assert!(format.supports_strict_validation());
        strict_validate_bytes(format, source).unwrap_or_else(|e| panic!("{format:?}: {e}"));
        assert!(!describe_bytes(format, source).unwrap().is_empty());
        parse_bytes(format, source).unwrap();
        let exported = convert(format, Format::Json, source).unwrap();
        let restored = convert(Format::Json, format, &exported).unwrap();
        assert_eq!(
            convert(format, Format::Json, &restored).unwrap(),
            exported,
            "{format:?}"
        );
        if matches!(format, Format::Aac | Format::Ogg | Format::Opus) {
            assert_eq!(restored, source, "{format:?}");
        }
    }
}

#[test]
fn native_media_formats_reject_incomplete_or_wrong_containers() {
    for (format, source) in EXAMPLES {
        assert!(
            parse_bytes(format, &source[..source.len() / 2]).is_err(),
            "{format:?}"
        );
    }
    assert!(parse_bytes(Format::Mov, EXAMPLES[1].1).is_err());
    assert!(parse_bytes(Format::M4a, EXAMPLES[2].1).is_err());
    assert!(parse_bytes(Format::Mkv, EXAMPLES[5].1).is_err());
    assert!(parse_bytes(Format::Opus, EXAMPLES[3].1).is_err());
    let mut broken = EXAMPLES[3].1.to_vec();
    *broken.last_mut().unwrap() ^= 1;
    assert!(
        parse_bytes(Format::Ogg, &broken)
            .unwrap_err()
            .to_string()
            .contains("CRC")
    );
}

#[test]
fn tiff_native_pixels_roundtrip_and_convert_to_png() {
    let source = include_bytes!("fixtures/media/pixels.tiff");
    let image = decode_image(Format::Tiff, source).unwrap();
    assert_eq!((image.width, image.height), (9, 7));
    let png = convert(Format::Tiff, Format::Png, source).unwrap();
    assert_eq!(image, decode_image(Format::Png, &png).unwrap());
    assert_eq!(
        image,
        decode_image(Format::Tiff, &encode_image(Format::Tiff, &image).unwrap()).unwrap()
    );
    let rgba = Raster {
        width: 2,
        height: 1,
        rgba: vec![1, 2, 3, 0, 100, 44, 99, 123],
    };
    let tiff = encode_image(Format::Tiff, &rgba).unwrap();
    assert_eq!(rgba, decode_image(Format::Tiff, &tiff).unwrap());
    assert!(decode_image(Format::Tiff, &tiff[..tiff.len() - 1]).is_err());
}

#[test]
fn svg_is_a_real_document_not_a_substring_match() {
    let source = br#"<?xml version="1.0"?><svg xmlns="http://www.w3.org/2000/svg"><path d="M1 2 L3 4"/></svg>"#;
    let value = parse_bytes(Format::Svg, source).unwrap();
    assert_eq!(format_bytes(Format::Svg, &value).unwrap(), source);
    let json = convert(Format::Svg, Format::Json, source).unwrap();
    assert_eq!(convert(Format::Json, Format::Svg, &json).unwrap(), source);
    for other in [
        b"<!-- <svg/> --><something/>".as_slice(),
        b"<svgx/>",
        b"<svg/><svg/>",
        b"<svg xmlns='urn:not-svg'/>",
        b"<svg><g></svg>",
    ] {
        assert!(
            strict_validate_bytes(Format::Svg, other).is_err(),
            "{other:?}"
        );
    }
    assert!(
        parse_bytes(
            Format::Svg,
            b"<v:svg xmlns:v='http://www.w3.org/2000/svg'/>"
        )
        .is_ok()
    );
}

#[test]
fn tiff_native_strips_decode_lzw_deflate_and_packbits() {
    let base = decode_image(Format::Tiff, include_bytes!("fixtures/media/pixels.tiff")).unwrap();
    for input in [
        include_bytes!("fixtures/media/pixels-LZW.tiff").as_slice(),
        include_bytes!("fixtures/media/pixels-Zip.tiff").as_slice(),
        include_bytes!("fixtures/media/pixels-RLE.tiff").as_slice(),
    ] {
        assert_eq!(decode_image(Format::Tiff, input).unwrap(), base);
    }
}

#[test]
fn webm_opus_keeps_the_final_discard_padding() {
    let source = include_bytes!("fixtures/media/audio.webm");
    let json = convert(Format::Webm, Format::Json, source).unwrap();
    assert!(
        std::str::from_utf8(&json)
            .unwrap()
            .contains("discard_padding_ns")
    );
    let rebuilt = convert(Format::Json, Format::Webm, &json).unwrap();
    assert_eq!(convert(Format::Webm, Format::Json, &rebuilt).unwrap(), json);
}

#[test]
fn tiff_big_endian_multistrip_lzw_grows_the_dictionary() {
    let source = include_bytes!("fixtures/media/noise-msb.tiff");
    assert_eq!(&source[..4], b"MM\0*");
    let raster = decode_image(Format::Tiff, source).unwrap();
    assert_eq!((raster.width, raster.height), (53, 37));
    assert!(raster.rgba.chunks_exact(4).all(|px| px[3] == 255));
    assert!(raster.rgba.windows(4).any(|p| p[0] != p[1]));
}

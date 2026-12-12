#![cfg(all(feature = "png", feature = "json"))]

use omnifile::api::{Format, Raster, convert, decode_image, encode_image};

#[test]
fn png_rgba_and_json_roundtrip() {
    let samples = [255, 0, 0, 255, 0, 128, 0, 11, 0, 0, 255, 222, 4, 5, 6, 0];
    let expected = Raster {
        width: 2,
        height: 2,
        rgba: samples.into(),
    };
    let png = encode_image(Format::Png, &expected).unwrap();
    assert_eq!(decode_image(Format::Png, &png).unwrap(), expected);
    let json = convert(Format::Png, Format::Json, &png).unwrap();
    let png = convert(Format::Json, Format::Png, &json).unwrap();
    assert_eq!(decode_image(Format::Png, &png).unwrap(), expected);
    assert!(decode_image(Format::Png, &png[..20]).is_err());
}

#[cfg(feature = "webp")]
#[test]
fn png_to_lossless_webp_keeps_rgba() {
    let source = Raster {
        width: 3,
        height: 2,
        rgba: vec![
            0, 20, 30, 255, 1, 2, 3, 7, 9, 10, 11, 255, 77, 78, 79, 80, 11, 5, 0, 254, 32, 63, 29,
            100,
        ],
    };
    let png = encode_image(Format::Png, &source).unwrap();
    let webp = convert(Format::Png, Format::Webp, &png).unwrap();
    assert_eq!(decode_image(Format::Webp, &webp).unwrap(), source);
}

#[cfg(feature = "jpeg")]
#[test]
fn png_to_baseline_jpeg_keeps_dimensions_and_nearby_luma() {
    let source = Raster {
        width: 9,
        height: 7,
        rgba: [130, 130, 130, 255].repeat(9 * 7),
    };
    let png = encode_image(Format::Png, &source).unwrap();
    let jpg = convert(Format::Png, Format::Jpeg, &png).unwrap();
    let again = decode_image(Format::Jpeg, &jpg).unwrap();
    assert_eq!((again.width, again.height), (9, 7));
    assert!(
        again
            .rgba
            .chunks_exact(4)
            .all(|p| p[0].abs_diff(130) <= 3 && p[3] == 255)
    );
}

use crate::core::omni::errors::ExchangeError;
use crate::core::omni::raster::Raster;

use super::{decode, encode};

fn gradient(width: u32, height: u32, grayscale: bool) -> Raster {
    let mut rgba = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let red = (x * 3 + y * 2) as u8;
            let (green, blue) = if grayscale {
                (red, red)
            } else {
                ((x * 2 + y * 2) as u8, (x + y * 4) as u8)
            };
            rgba.extend([red, green, blue, (x + y) as u8]);
        }
    }
    Raster {
        width,
        height,
        rgba,
    }
}

#[test]
fn round_trips_color_and_grayscale_with_partial_mcus() {
    for grayscale in [false, true] {
        let input = gradient(19, 13, grayscale);
        let bytes = encode(&input).expect("encode raster");
        let output = decode(&bytes).expect("decode JPEG");
        assert_eq!((output.width, output.height), (19, 13));
        for (converted, source) in output.rgba.chunks_exact(4).zip(input.rgba.chunks_exact(4)) {
            assert_eq!(converted[3], 255, "JPEG has no alpha");
            for i in 0..3 {
                assert!(
                    converted[i].abs_diff(source[i]) <= 5,
                    "{converted:?} vs {source:?}"
                );
            }
        }
    }
}

#[test]
fn rejects_missing_markers_progressive_and_invalid_pixels() {
    let source = gradient(16, 8, false);
    let bytes = encode(&source).expect("encode raster");
    for cut in [0, 3, bytes.len() - 3, bytes.len() - 1] {
        assert!(decode(&bytes[..cut]).is_err());
    }
    let frame = bytes
        .windows(2)
        .position(|pair| pair == [0xff, 0xc0])
        .expect("SOF0");
    let mut progressive = bytes.to_vec();
    progressive[frame + 1] = 0xc2;
    assert!(matches!(
        decode(&progressive),
        Err(ExchangeError::Unsupported(_))
    ));
    assert!(
        encode(&Raster {
            rgba: vec![0],
            ..source
        })
        .is_err()
    );
}

#[test]
fn restart_boundaries_reset_dc_prediction() {
    let source = Raster {
        width: 8,
        height: 8,
        rgba: vec![64; 8 * 8 * 4],
    };
    let bytes = encode(&source).expect("encode gray tile");
    let frame = bytes
        .windows(2)
        .position(|pair| pair == [0xff, 0xc0])
        .expect("SOF0");
    let scan = bytes
        .windows(2)
        .position(|pair| pair == [0xff, 0xda])
        .expect("SOS");
    let scan_length = usize::from(u16::from_be_bytes([bytes[scan + 2], bytes[scan + 3]]));
    let payload = scan + 2 + scan_length;
    let entropy = &bytes[payload..bytes.len() - 2];
    let mut restarted = bytes[..scan].to_vec();
    restarted[frame + 7..frame + 9].copy_from_slice(&16u16.to_be_bytes());
    restarted.extend([0xff, 0xdd, 0, 4, 0, 1]);
    restarted.extend(&bytes[scan..payload]);
    restarted.extend(entropy);
    restarted.extend([0xff, 0xd0]);
    restarted.extend(entropy);
    restarted.extend([0xff, 0xd9]);
    let result = decode(&restarted).expect("decode with restart");
    assert_eq!((result.width, result.height), (16, 8));
    assert!(result.rgba.chunks_exact(4).all(|p| p == [64, 64, 64, 255]));
}

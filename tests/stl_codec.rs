#![cfg(feature = "stl")]

use omnifile::api::{Format, StlTriangle, convert, parse_stl, write_stl_ascii, write_stl_binary};

#[test]
fn stl_ascii_binary_and_json_preserve_triangle() {
    let triangle = StlTriangle {
        normal: [0.0, 0.0, 1.0],
        vertices: [[0.0; 3], [1.25, 0.0, 0.0], [0.0, 1.5, 0.0]],
        attribute: 42,
    };
    let binary = write_stl_binary(&[triangle]).unwrap();
    assert_eq!(parse_stl(&binary).unwrap(), [triangle]);
    assert!(parse_stl(&binary[..binary.len() - 1]).is_err());
    let json = convert(Format::Stl, Format::Json, &binary).unwrap();
    assert_eq!(
        parse_stl(&convert(Format::Json, Format::Stl, &json).unwrap()).unwrap(),
        [triangle]
    );
    assert!(write_stl_ascii(&[triangle]).is_err());
    let ascii_triangle = StlTriangle {
        attribute: 0,
        ..triangle
    };
    assert_eq!(
        parse_stl(write_stl_ascii(&[ascii_triangle]).unwrap().as_bytes()).unwrap(),
        [ascii_triangle]
    );
}

use super::GltfDocument;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};
use crate::core::omni::geometry::GeometryDocument;

pub fn read(input: &[u8]) -> ExchangeResult<GltfDocument> {
    let s = std::str::from_utf8(input).map_err(|_| ExchangeError::Utf8)?;
    if !s.contains("\"asset\"") || !s.contains("\"version\"") {
        return Err(ExchangeError::Invalid("invalid glTF JSON document"));
    }
    Ok(GltfDocument {
        bytes: input.to_vec(),
    })
}

pub fn read_geometry(input: &[u8]) -> ExchangeResult<GeometryDocument> {
    let value = crate::core::omni::parser::parse(
        crate::core::omni::parser::Format::Json,
        std::str::from_utf8(input).map_err(|_| ExchangeError::Utf8)?,
    )
    .map_err(|_| ExchangeError::Invalid("invalid glTF JSON document"))?;
    let buffers = field(&value, "buffers")
        .and_then(|v| v.as_array())
        .ok_or(ExchangeError::Invalid("glTF has no buffers"))?;
    let uri =
        field(&buffers[0], "uri")
            .and_then(|v| v.as_str())
            .ok_or(ExchangeError::Unsupported(
                "GLTF requires an embedded data buffer",
            ))?;
    let encoded = uri
        .strip_prefix("data:application/octet-stream;base64,")
        .ok_or(ExchangeError::Unsupported("GLTF buffer URI is not base64"))?;
    let binary = decode_base64(encoded)?;
    let json_len = input.len();
    let mut json = input.to_vec();
    while !json.len().is_multiple_of(4) {
        json.push(b' ');
    }
    let mut glb = Vec::with_capacity(12 + 8 + json.len() + 8 + binary.len());
    glb.extend_from_slice(b"glTF");
    glb.extend_from_slice(&2u32.to_le_bytes());
    glb.extend_from_slice(&((12 + 8 + json.len() + 8 + binary.len()) as u32).to_le_bytes());
    glb.extend_from_slice(&(json.len() as u32).to_le_bytes());
    glb.extend_from_slice(b"JSON");
    glb.extend_from_slice(&json);
    glb.extend_from_slice(&(binary.len() as u32).to_le_bytes());
    glb.extend_from_slice(b"BIN\0");
    glb.extend_from_slice(&binary);
    let _ = json_len;
    crate::mesh::glb::read_geometry(&glb)
}

fn field<'a>(
    value: &'a crate::core::omni::value::OmniValue,
    key: &str,
) -> Option<&'a crate::core::omni::value::OmniValue> {
    value
        .as_map()?
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

fn decode_base64(input: &str) -> ExchangeResult<Vec<u8>> {
    let mut out = Vec::new();
    let mut block = [0u8; 4];
    let mut count = 0;
    for byte in input.bytes().filter(|b| !b.is_ascii_whitespace()) {
        if byte == b'=' {
            break;
        }
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err(ExchangeError::Invalid("invalid base64 GLTF buffer")),
        };
        block[count] = value;
        count += 1;
        if count == 4 {
            out.extend_from_slice(&[
                (block[0] << 2) | (block[1] >> 4),
                (block[1] << 4) | (block[2] >> 2),
                (block[2] << 6) | block[3],
            ]);
            count = 0;
        }
    }
    if count == 2 {
        out.push((block[0] << 2) | (block[1] >> 4));
    }
    if count == 3 {
        out.extend_from_slice(&[
            (block[0] << 2) | (block[1] >> 4),
            (block[1] << 4) | (block[2] >> 2),
        ]);
    }
    Ok(out)
}

use std::fmt::Write;

use super::StlTriangle;
use super::value::{MAX_TRIANGLES, invalid};
use crate::api::ConvertError;

fn validate(triangles: &[StlTriangle]) -> Result<(), ConvertError> {
    if triangles.len() > MAX_TRIANGLES {
        return Err(invalid("triangle limit exceeded"));
    }
    if !triangles
        .iter()
        .flat_map(StlTriangle::values)
        .all(f64::is_finite)
    {
        return Err(invalid("non-finite coordinate"));
    }
    Ok(())
}

/// Writes text STL without reducing numeric precision.
pub fn write_stl_ascii(triangles: &[StlTriangle]) -> Result<String, ConvertError> {
    validate(triangles)?;
    let mut out = String::from("solid omnifile\n");
    for t in triangles {
        if t.attribute != 0 {
            return Err(invalid("ASCII STL cannot preserve binary attributes"));
        }
        let [x, y, z] = t.normal;
        writeln!(out, "  facet normal {x} {y} {z}\n    outer loop").unwrap();
        for [x, y, z] in t.vertices {
            writeln!(out, "      vertex {x} {y} {z}").unwrap();
        }
        out.push_str("    endloop\n  endfacet\n");
    }
    out.push_str("endsolid omnifile\n");
    Ok(out)
}

/// Writes binary STL, encoding coordinates as f32 as required by the format.
pub fn write_stl_binary(triangles: &[StlTriangle]) -> Result<Vec<u8>, ConvertError> {
    validate(triangles)?;
    let mut out = vec![0u8; 80];
    out.extend_from_slice(&(triangles.len() as u32).to_le_bytes());
    for t in triangles {
        for value in t.values() {
            let narrowed = value as f32;
            if !narrowed.is_finite() {
                return Err(invalid("coordinate is out of range for binary STL"));
            }
            out.extend_from_slice(&narrowed.to_le_bytes());
        }
        out.extend_from_slice(&t.attribute.to_le_bytes());
    }
    Ok(out)
}

use crate::core::omni::value::OmniValue;
pub(crate) fn write_omni(value: &OmniValue) -> Result<Vec<u8>, ConvertError> {
    {
        let rows = field(value, "triangles")?
            .as_array()
            .ok_or_else(|| invalid("expected triangles array"))?;
        if rows.len() > 8_000 {
            return Err(invalid("JSON bridge supports at most 8,000 triangles"));
        }
        let mut triangles = Vec::with_capacity(rows.len());
        for row in rows {
            let vertices = field(row, "vertices")?
                .as_array()
                .filter(|v| v.len() == 3)
                .ok_or_else(|| invalid("expected three vertices"))?;
            triangles.push(StlTriangle {
                normal: vector(field(row, "normal")?)?,
                vertices: [
                    vector(&vertices[0])?,
                    vector(&vertices[1])?,
                    vector(&vertices[2])?,
                ],
                attribute: field(row, "attribute")?
                    .as_integer()
                    .and_then(|n| u16::try_from(n).ok())
                    .ok_or_else(|| invalid("expected u16 attribute"))?,
            });
        }
        if triangles.iter().any(|t| t.attribute != 0) {
            for t in &triangles {
                for &v in t.normal.iter().chain(t.vertices.iter().flatten()) {
                    if f64::from(v as f32) != v {
                        return Err(invalid(
                            "binary attributes would require reducing coordinate precision",
                        ));
                    }
                }
            }
            return write_stl_binary(&triangles);
        }
        return write_stl_ascii(&triangles).map(String::into_bytes);
    }
}

fn field<'a>(value: &'a OmniValue, name: &str) -> Result<&'a OmniValue, ConvertError> {
    value
        .as_map()
        .and_then(|map| map.iter().find(|(k, _)| k == name))
        .map(|(_, v)| v)
        .ok_or_else(|| invalid(name))
}

fn vector(value: &OmniValue) -> Result<[f64; 3], ConvertError> {
    let values = value
        .as_array()
        .filter(|v| v.len() == 3)
        .ok_or_else(|| invalid("expected xyz vector"))?;
    let mut coords = [0.0; 3];
    for (x, v) in coords.iter_mut().zip(values) {
        *x = v
            .as_float()
            .or_else(|| v.as_integer().map(|n| n as f64))
            .filter(|x| x.is_finite())
            .ok_or_else(|| invalid("expected finite coordinate"))?;
    }
    Ok(coords)
}

pub(crate) fn text_error() -> ConvertError {
    invalid("use format_bytes, write_file, or convert for STL output")
}

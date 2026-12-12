use super::binary::{hex, unhex};
use super::ebml::{MAX_PRIVATE, Result, element, float, invalid, next, put_uint, shape, uint};
use crate::api::OmniValue;

pub(super) type Object = Vec<(String, OmniValue)>;

pub(super) fn set(fields: &mut Object, key: &str, value: OmniValue) {
    if let Some((_, current)) = fields.iter_mut().find(|(k, _)| k == key) {
        *current = value;
    } else {
        fields.push((key.to_owned(), value));
    }
}

pub(super) fn get<'a>(fields: &'a [(String, OmniValue)], key: &str) -> Option<&'a OmniValue> {
    fields.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

pub(super) fn int(fields: &[(String, OmniValue)], key: &str) -> Option<u64> {
    get(fields, key)
        .and_then(OmniValue::as_integer)
        .and_then(|v| u64::try_from(v).ok())
}

pub(super) fn require(fields: &[(String, OmniValue)], key: &str) -> Result<u64> {
    int(fields, key).ok_or_else(|| shape(&format!("{key} : entier positif ou nul attendu")))
}

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Uint,
    Uid,
    Float,
    Text,
    Hex,
}

pub(super) type Schema = &'static [(u32, &'static str, Kind)];

pub(super) fn read_field(id: u32, data: &[u8], schema: Schema, fields: &mut Object) -> Result<()> {
    let Some(&(_, key, kind)) = schema.iter().find(|(i, _, _)| *i == id) else {
        return Ok(());
    };
    if get(fields, key).is_some() {
        return Err(invalid(&format!("champ {key} en double")));
    }
    let value = match kind {
        Kind::Uint => OmniValue::Integer(
            i64::try_from(uint(data)?).map_err(|_| invalid("entier EBML hors de la plage Omni"))?,
        ),
        Kind::Uid => OmniValue::String(uint(data)?.to_string()),
        Kind::Float => OmniValue::Float(float(data)?),
        Kind::Text if data.len() <= 4096 => OmniValue::String(
            std::str::from_utf8(data)
                .map_err(|_| invalid("texte EBML non UTF-8"))?
                .trim_end_matches('\0')
                .to_owned(),
        ),
        Kind::Hex if data.len() <= MAX_PRIVATE => OmniValue::String(hex(data)),
        _ => return Err(invalid("champ EBML trop long")),
    };
    set(fields, key, value);
    Ok(())
}

pub(super) fn read(mut data: &[u8], schema: Schema) -> Result<Object> {
    let mut fields = Object::new();
    while !data.is_empty() {
        let e = next(&mut data, false)?;
        read_field(e.id, e.data, schema, &mut fields)?;
    }
    Ok(fields)
}

pub(super) fn write(schema: Schema, fields: &[(String, OmniValue)]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    for &(id, key, kind) in schema {
        let Some(value) = get(fields, key) else {
            continue;
        };
        let bad = || shape(&format!("champ {key} invalide"));
        match kind {
            Kind::Uint => put_uint(id, require(fields, key)?, &mut out)?,
            Kind::Uid => {
                let n = value
                    .as_str()
                    .and_then(|s| s.parse().ok())
                    .or_else(|| int(fields, key))
                    .ok_or_else(bad)?;
                if n == 0 {
                    return Err(bad());
                }
                put_uint(id, n, &mut out)?;
            }
            Kind::Float => {
                let n = value
                    .as_float()
                    .or_else(|| value.as_integer().map(|n| n as f64))
                    .filter(|n| n.is_finite() && *n >= 0.0)
                    .ok_or_else(bad)?;
                element(id, &n.to_be_bytes(), &mut out)?;
            }
            Kind::Text => {
                let text = value
                    .as_str()
                    .filter(|s| s.len() <= 4096 && !s.contains('\0'))
                    .ok_or_else(bad)?;
                element(id, text.as_bytes(), &mut out)?;
            }
            Kind::Hex => element(
                id,
                &unhex(value.as_str().ok_or_else(bad)?, MAX_PRIVATE)?,
                &mut out,
            )?,
        }
    }
    Ok(out)
}

use crate::api::ConvertError;

pub(super) const EBML: u32 = 0x1A45_DFA3;
pub(super) const SEGMENT: u32 = 0x1853_8067;
pub(super) const INFO: u32 = 0x1549_A966;
pub(super) const TRACKS: u32 = 0x1654_AE6B;
pub(super) const CLUSTER: u32 = 0x1F43_B675;
pub(super) const MAX_FILE: usize = 32 * 1024 * 1024;
pub(super) const MAX_TRACKS: usize = 64;
pub(super) const MAX_PACKETS: usize = 65_536;
pub(super) const MAX_PAYLOAD: usize = 8 * 1024 * 1024;
pub(super) const MAX_PRIVATE: usize = 1024 * 1024;

pub(super) type Result<T> = std::result::Result<T, ConvertError>;

pub(super) fn invalid(context: &str) -> ConvertError {
    ConvertError::parse(format!("Matroska : {context}"))
}

pub(super) fn shape(context: &str) -> ConvertError {
    ConvertError::structure(format!("Matroska : {context}"))
}

/// Consumes an EBML variable-sized integer. IDs retain their width marker.
pub(super) fn vint<'a>(input: &mut &'a [u8], id: bool) -> Result<(u64, u64)> {
    let first = *input.first().ok_or_else(|| invalid("VINT manquant"))?;
    let width = first.leading_zeros() as usize + 1;
    if width > if id { 4 } else { 8 } || input.len() < width {
        return Err(invalid("largeur de VINT invalide"));
    }
    let marker = 1u8 << (8 - width);
    let mut value = u64::from(if id { first } else { first & (marker - 1) });
    for &byte in &input[1..width] {
        value = (value << 8) | u64::from(byte);
    }
    *input = &input[width..];
    Ok((value, (1u64 << (7 * width)) - 1))
}

pub(super) struct Element<'a> {
    pub id: u32,
    pub data: &'a [u8],
}

pub(super) fn next<'a>(input: &mut &'a [u8], allow_segment_unknown: bool) -> Result<Element<'a>> {
    let (id, _) = vint(input, true)?;
    let (size, unknown) = vint(input, false)?;
    let id = id as u32;
    let size = if size == unknown {
        if id != SEGMENT || !allow_segment_unknown {
            return Err(invalid("taille EBML inconnue hors du segment"));
        }
        input.len()
    } else {
        usize::try_from(size).map_err(|_| invalid("taille EBML trop grande"))?
    };
    let data = input
        .get(..size)
        .ok_or_else(|| invalid("élément EBML tronqué"))?;
    *input = &input[size..];
    Ok(Element { id, data })
}

pub(super) fn encode_vint(value: u64, out: &mut Vec<u8>) -> Result<()> {
    for width in 1..=8 {
        let marker = 1u64 << (7 * width);
        if value < marker - 1 {
            out.extend_from_slice(&(marker | value).to_be_bytes()[8 - width..]);
            return Ok(());
        }
    }
    Err(shape("VINT trop grand"))
}

pub(super) fn element(id: u32, body: &[u8], out: &mut Vec<u8>) -> Result<()> {
    if out.len().saturating_add(body.len()).saturating_add(12) > MAX_FILE {
        return Err(shape("taille limite du conteneur dépassée"));
    }
    let id_bytes = id.to_be_bytes();
    let leading = (id.leading_zeros() / 8) as usize;
    out.extend_from_slice(&id_bytes[leading..]);
    encode_vint(body.len() as u64, out)?;
    out.extend_from_slice(body);
    Ok(())
}

pub(super) fn uint(data: &[u8]) -> Result<u64> {
    if data.len() > 8 {
        return Err(invalid("entier EBML trop grand"));
    }
    Ok(data.iter().fold(0, |v, &b| (v << 8) | u64::from(b)))
}

pub(super) fn put_uint(id: u32, n: u64, out: &mut Vec<u8>) -> Result<()> {
    let bytes = n.to_be_bytes();
    element(id, &bytes[((n.leading_zeros() / 8) as usize).min(7)..], out)
}

pub(super) fn float(data: &[u8]) -> Result<f64> {
    let n = match data.len() {
        4 => f64::from(f32::from_be_bytes(data.try_into().expect("checked size"))),
        8 => f64::from_be_bytes(data.try_into().expect("checked size")),
        _ => return Err(invalid("flottant EBML invalide")),
    };
    n.is_finite()
        .then_some(n)
        .ok_or_else(|| invalid("flottant EBML non fini"))
}

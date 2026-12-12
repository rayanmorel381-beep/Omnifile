use super::{
    lexer::Header,
    parser,
    value::{MAX_BYTES, MAX_FRAMES},
};
use crate::core::omni::{errors::ConvertError, value::OmniValue as Value};

const REPRESENTATION: &str = "mpeg-layer-3-frames-v1";

pub(crate) fn parse_omni(input: &[u8]) -> Result<Value, ConvertError> {
    let stream = parser::read(input).map_err(|error| ConvertError::parse(error.to_string()))?;
    let frames = stream
        .frames
        .into_iter()
        .map(|frame| {
            let header = frame.header;
            let number = |n: usize| Value::Integer(n as i64);
            object([
                ("header_hex", Value::String(hex(&header.raw))),
                ("payload_hex", Value::String(hex(frame.payload))),
                ("mpeg_version", Value::String(header.version.into())),
                ("bitrate_kbps", number(header.bitrate_kbps)),
                ("sample_rate_hz", number(header.sample_rate_hz)),
                ("samples_per_frame", number(header.samples_per_frame)),
                ("channels", number(header.channels)),
                ("channel_mode", Value::String(header.mode.into())),
                ("crc_present", Value::Bool(header.crc_size != 0)),
                ("side_info_bytes", number(header.side_info_size)),
                (
                    "main_data_begin",
                    number(header.reservoir_offset(frame.payload)),
                ),
            ])
        })
        .collect();
    let tag = |bytes: Option<&[u8]>| bytes.map_or(Value::Null, |v| Value::String(hex(v)));
    Ok(object([
        ("representation", Value::String(REPRESENTATION.into())),
        ("id3v2_hex", tag(stream.id3v2)),
        ("frames", Value::Array(frames)),
        ("id3v1_hex", tag(stream.id3v1)),
    ]))
}

pub(crate) fn write_omni(value: &Value) -> Result<Vec<u8>, ConvertError> {
    if field(value, "representation")?.as_str() != Some(REPRESENTATION) {
        return Err(ConvertError::structure(
            "expected an MPEG Layer III frame document",
        ));
    }
    let frames = field(value, "frames")?
        .as_array()
        .filter(|frames| !frames.is_empty() && frames.len() <= MAX_FRAMES)
        .ok_or_else(|| ConvertError::structure("invalid MPEG Layer III frame count"))?;
    let mut output = tag(value, "id3v2_hex", MAX_BYTES)?;
    if !output.is_empty()
        && parser::id3v2_length(&output).map_err(|e| ConvertError::structure(e.to_string()))?
            != output.len()
    {
        return Err(ConvertError::structure("invalid ID3v2 metadata size"));
    }
    for frame in frames {
        let header_raw = bytes(field(frame, "header_hex")?, 4)?;
        let header = Header::read(&header_raw)
            .map_err(|error| ConvertError::structure(error.to_string()))?;
        let expected = header.frame_size - 4;
        let payload = bytes(field(frame, "payload_hex")?, expected)?;
        if payload.len() != expected {
            return Err(ConvertError::structure(
                "MPEG Layer III frame size mismatch",
            ));
        }
        // Hex fields are authoritative; the descriptive fields can be omitted.
        append(&mut output, &header_raw)?;
        append(&mut output, &payload)?;
    }
    let trailer = tag(value, "id3v1_hex", 128)?;
    if !trailer.is_empty() && !parser::is_id3v1(&trailer) {
        return Err(ConvertError::structure("invalid ID3v1 metadata"));
    }
    append(&mut output, &trailer)?;
    Ok(output)
}

fn object<const N: usize>(entries: [(&str, Value); N]) -> Value {
    Value::Map(
        entries
            .into_iter()
            .map(|(key, value)| (key.into(), value))
            .collect(),
    )
}

fn field<'a>(value: &'a Value, key: &str) -> Result<&'a Value, ConvertError> {
    let fields = value
        .as_map()
        .ok_or_else(|| ConvertError::structure("expected an MPEG Layer III object"))?;
    let mut matches = fields.iter().filter(|(name, _)| name == key);
    let Some((_, entry)) = matches.next() else {
        return Err(ConvertError::structure(format!(
            "missing MPEG Layer III field {key}"
        )));
    };
    if matches.next().is_some() {
        return Err(ConvertError::structure(format!(
            "duplicate MPEG Layer III field {key}"
        )));
    }
    Ok(entry)
}

fn tag(value: &Value, key: &str, max: usize) -> Result<Vec<u8>, ConvertError> {
    match field(value, key)? {
        Value::Null => Ok(Vec::new()),
        value => bytes(value, max).and_then(|bytes| {
            if bytes.is_empty() {
                Err(ConvertError::structure("an absent MP3 tag must be null"))
            } else {
                Ok(bytes)
            }
        }),
    }
}

fn append(output: &mut Vec<u8>, next: &[u8]) -> Result<(), ConvertError> {
    if next.len() > MAX_BYTES - output.len() {
        return Err(ConvertError::structure(
            "MP3 exceeds the 64 MiB output limit",
        ));
    }
    output.extend_from_slice(next);
    Ok(())
}

fn hex(input: &[u8]) -> String {
    const DIGITS: &[u8] = b"0123456789abcdef";
    let mut output = String::with_capacity(input.len() * 2);
    for &byte in input {
        output.push(char::from(DIGITS[usize::from(byte >> 4)]));
        output.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    output
}

fn bytes(value: &Value, max: usize) -> Result<Vec<u8>, ConvertError> {
    let input = value
        .as_str()
        .filter(|v| v.len() % 2 == 0 && v.len() / 2 <= max)
        .ok_or_else(|| ConvertError::structure("invalid MPEG Layer III hex field size"))?;
    let nibble = |digit: u8| char::from(digit).to_digit(16).map(|d| d as u8);
    input
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            nibble(pair[0])
                .zip(nibble(pair[1]))
                .map(|(high, low)| high * 16 + low)
                .ok_or_else(|| ConvertError::structure("non-hexadecimal MPEG Layer III field"))
        })
        .collect()
}

//! Format-neutral parsing, validation, analysis, normalization, and conversion.
//!
//! This module powers the public `omnifile::api` facade and routes requests to
//! the individual format implementations.

use super::errors::{ConvertError, ErrorContext};
use super::value::OmniValue;
use super::value::{field, workbook_to_table};
use super::writter::{node_count, value_depth, write_omni};
#[cfg(feature = "pdf")]
use crate::desktop::pdf::writer::PdfImageAsset;
use std::io::{Read, Write};

pub use super::format::Format;

/// Summary produced by [`analyze`] or [`analyze_bytes`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalysisReport {
    /// The format that was analyzed.
    pub format: Format,
    /// Total size of the input in bytes.
    pub input_size: usize,
    /// Whether the analyzed format is binary-oriented.
    pub is_binary: bool,
    /// Result of the regular validation pass.
    pub valid: bool,
    /// Result of the stricter semantic validation pass.
    pub strict_valid: bool,
    /// Root `OmniValue` kind when parsing succeeded.
    pub root_kind: Option<&'static str>,
    /// Maximum structural depth when parsing succeeded.
    pub depth: Option<usize>,
    /// Number of nodes in the parsed tree when parsing succeeded.
    pub node_count: Option<usize>,
    /// Lightweight descriptive tags extracted from the content.
    pub tags: Vec<String>,
    /// Human-readable warnings about lossiness, suspicious structure, or size.
    pub warnings: Vec<String>,
}

fn push_unique_warning(warnings: &mut Vec<String>, warning: String) {
    if !warnings.iter().any(|existing| existing == &warning) {
        warnings.push(warning);
    }
}

fn push_format_warning_hints(warnings: &mut Vec<String>, fmt: Format, parsed: Option<&OmniValue>) {
    match fmt {
        Format::Csv => push_unique_warning(
            warnings,
            "[lossy-format] csv is tabular and may flatten nested values".to_owned(),
        ),
        Format::Ini => push_unique_warning(
            warnings,
            "[lossy-format] ini is section-based and may stringify arrays or nulls".to_owned(),
        ),
        Format::Markdown => push_unique_warning(
            warnings,
            "[presentation-format] markdown emphasizes layout and may lose machine-readable structure"
                .to_owned(),
        ),
        Format::Pdf => push_unique_warning(
            warnings,
            "[presentation-format] pdf conversions rely on text extraction and are inherently lossy"
                .to_owned(),
        ),
        _ => {}
    }

    if matches!(
        fmt,
        Format::Csv | Format::Ini | Format::Markdown | Format::Pdf
    ) && matches!(
        parsed,
        Some(OmniValue::Map(_) | OmniValue::Array(_) | OmniValue::Table { .. })
    ) {
        push_unique_warning(
            warnings,
            format!(
                "[nested-structure] {} may need textual fallbacks for deep or mixed data",
                fmt.as_str()
            ),
        );
    }
}

fn line_column_from_offset(input: &[u8], offset: usize) -> (usize, usize) {
    let end = core::cmp::min(offset, input.len());
    let mut line = 1usize;
    let mut column = 1usize;
    let mut idx = 0usize;

    while idx < end {
        if input[idx] == b'\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
        idx += 1;
    }

    (line, column)
}

fn excerpt_around(input: &[u8], offset: usize) -> Option<String> {
    if input.is_empty() {
        return None;
    }

    let anchor = core::cmp::min(offset, input.len().saturating_sub(1));
    let mut start = anchor;
    while start > 0 && !matches!(input[start - 1], b'\n' | b'\r') {
        start -= 1;
    }

    let mut end = anchor;
    while end < input.len() && !matches!(input[end], b'\n' | b'\r') {
        end += 1;
    }

    let excerpt = String::from_utf8_lossy(&input[start..end])
        .replace(['\r', '\n', '\t'], " ")
        .trim()
        .chars()
        .take(120)
        .collect::<String>();

    if excerpt.is_empty() {
        None
    } else {
        Some(excerpt)
    }
}

pub(crate) fn parse_error_with_context(
    fmt: Format,
    input: &[u8],
    offset: usize,
    message: impl Into<String>,
) -> ConvertError {
    let (line, column) = line_column_from_offset(input, offset);
    ConvertError::parse(message).with_context(ErrorContext::new(
        Some(fmt.as_str()),
        offset,
        line,
        column,
        excerpt_around(input, offset),
    ))
}

pub(crate) fn utf8_error(fmt: Format, input: &[u8], error: std::str::Utf8Error) -> ConvertError {
    parse_error_with_context(fmt, input, error.valid_up_to(), "invalid utf-8")
}

/// Analyzes a text input and returns validation status, metrics, tags, and warnings.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{analyze, Format};
///
/// let report = analyze(Format::Csv, "name,age\nAlice,30\nBob")?;
/// assert!(report.valid);
/// assert_eq!(report.format, Format::Csv);
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn analyze(fmt: Format, input: &str) -> Result<AnalysisReport, ConvertError> {
    analyze_bytes(fmt, input.as_bytes())
}

/// Analyzes raw bytes and reports validation status, tags, structure metrics, and warnings.
pub fn analyze_bytes(fmt: Format, input: &[u8]) -> Result<AnalysisReport, ConvertError> {
    let mut warnings = Vec::new();

    let valid = match validate_bytes(fmt, input) {
        Ok(()) => true,
        Err(error) => {
            push_unique_warning(&mut warnings, error.to_string());
            false
        }
    };

    let strict_valid = match strict_validate_bytes(fmt, input) {
        Ok(()) => true,
        Err(error) => {
            push_unique_warning(&mut warnings, error.to_string());
            false
        }
    };

    let parsed = if valid {
        match parse_bytes(fmt, input) {
            Ok(value) => Some(value),
            Err(error) => {
                push_unique_warning(&mut warnings, error.to_string());
                None
            }
        }
    } else {
        None
    };

    let tags = if valid {
        match describe_bytes(fmt, input) {
            Ok(tags) => tags,
            Err(error) => {
                push_unique_warning(&mut warnings, error.to_string());
                Vec::new()
            }
        }
    } else {
        Vec::new()
    };

    if input.is_empty() {
        push_unique_warning(&mut warnings, "input is empty".to_owned());
    }
    if input.len() > 1024 * 1024 {
        push_unique_warning(&mut warnings, format!("large input: {} bytes", input.len()));
    }
    push_format_warning_hints(&mut warnings, fmt, parsed.as_ref());

    let root_kind = parsed.as_ref().map(OmniValue::type_name);
    let depth = parsed.as_ref().map(value_depth);
    let node_count = parsed.as_ref().map(node_count);

    if let Some(depth_value) = depth
        && depth_value > 32
    {
        push_unique_warning(
            &mut warnings,
            format!(
                "[deep-structure] nesting depth is {depth_value}, which may be expensive to process"
            ),
        );
    }
    if let Some(node_count_value) = node_count
        && node_count_value > 50_000
    {
        push_unique_warning(
            &mut warnings,
            format!("[large-structure] parsed tree contains {node_count_value} nodes"),
        );
    }

    Ok(AnalysisReport {
        format: fmt,
        input_size: input.len(),
        is_binary: fmt.is_binary(),
        valid,
        strict_valid,
        root_kind,
        depth,
        node_count,
        tags,
        warnings,
    })
}

/// Reads a file from disk and returns its [`AnalysisReport`].
pub fn analyze_file(fmt: Format, path: &std::path::Path) -> Result<AnalysisReport, ConvertError> {
    let bytes = std::fs::read(path).map_err(|e| ConvertError::parse(e.to_string()))?;
    analyze_bytes(fmt, &bytes)
}

/// Parses text input into the unified [`OmniValue`] representation.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{parse, Format, OmniValue};
///
/// let value = parse(Format::Json, r#"{"name":"Alice"}"#)?;
/// assert!(matches!(value, OmniValue::Map(_)));
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn parse(fmt: Format, input: &str) -> Result<OmniValue, ConvertError> {
    parse_bytes(fmt, input.as_bytes())
}

/// Performs fast syntax and structure validation for a text input.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{validate, Format};
///
/// validate(Format::Json, r#"{"ok":true}"#)?;
/// assert!(validate(Format::Json, "{").is_err());
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn validate(fmt: Format, input: &str) -> Result<(), ConvertError> {
    validate_bytes(fmt, input.as_bytes())
}

/// Renders an [`OmniValue`] into a target format as text.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{parse, render, Format};
///
/// let value = parse(Format::Json, r#"{"name":"Alice"}"#)?;
/// let yaml = render(Format::Yaml, &value)?;
/// assert!(yaml.contains("name: Alice"));
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn render(fmt: Format, value: &OmniValue) -> Result<String, ConvertError> {
    write_omni(fmt, value)
}

/// Alias for [`render`] kept for callers that prefer serialization terminology.
pub fn serialize(fmt: Format, value: &OmniValue) -> Result<String, ConvertError> {
    render(fmt, value)
}

/// Converts raw bytes from one supported format into another.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{convert, Format};
///
/// let out = convert(Format::Json, Format::Yaml, br#"{"name":"Alice"}"#)?;
/// let yaml = String::from_utf8(out).expect("yaml output should be utf-8");
/// assert!(yaml.contains("name: Alice"));
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn convert(from: Format, to: Format, input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    if from == to
        && matches!(
            from,
            Format::Docx | Format::Odt | Format::Ods | Format::Xlsx
        )
    {
        validate_bytes(from, input)?;
        return Ok(input.to_vec());
    }
    #[cfg(feature = "aiff")]
    if from == Format::Aiff && to == Format::Aiff {
        return crate::media::aiff::parser::normalize(input);
    }
    #[cfg(all(feature = "aiff", feature = "wav"))]
    match (from, to) {
        (Format::Wav, Format::Aiff) => return crate::media::aiff::parser::from_wave(input),
        (Format::Aiff, Format::Wav) => return crate::media::aiff::parser::to_wave(input),
        _ => {}
    }

    #[cfg(feature = "flac")]
    if from == Format::Flac && to == Format::Flac {
        return crate::media::flac::writer::normalize(input);
    }
    #[cfg(all(feature = "flac", feature = "wav"))]
    match (from, to) {
        (Format::Wav, Format::Flac) => return crate::media::flac::writer::from_wave(input),
        (Format::Flac, Format::Wav) => return crate::media::flac::decode::to_wave(input),
        _ => {}
    }

    #[cfg(feature = "pdf")]
    if from == Format::Pdf && to == Format::Pdf {
        validate_bytes(from, input)?;
        return Ok(input.to_vec());
    }
    #[cfg(feature = "pdf")]
    if from == Format::Markdown && to == Format::Pdf {
        return convert_with_pdf_images(from, to, input, &[]);
    }
    #[cfg(feature = "txt")]
    if from == Format::Markdown && to == Format::Txt {
        let plain = crate::desktop::markdown::parser::markdown_text(input)?;
        return format_bytes(to, &OmniValue::String(plain));
    }
    #[cfg(feature = "wav")]
    if from == Format::Wav && to == Format::Wav {
        return crate::media::wave::write_wav(&crate::media::wave::parse_wav(input)?);
    }
    if matches!(
        to,
        Format::Wav
            | Format::Flac
            | Format::Stl
            | Format::Png
            | Format::Jpeg
            | Format::Webp
            | Format::Mp3
            | Format::Mp4
            | Format::Mkv
    ) && from == Format::Json
    {
        strict_validate_bytes(Format::Json, input)?;
    }
    #[cfg(any(feature = "obj", feature = "dxf", feature = "stl"))]
    if matches!(from, Format::Obj | Format::Dxf | Format::Stl)
        && matches!(to, Format::Csv | Format::Tsv)
    {
        return format_bytes(
            to,
            &super::geometry::point_table(&read_geometry(from, input)?)?,
        );
    }
    #[cfg(any(feature = "png", feature = "jpeg", feature = "webp"))]
    if super::raster::handles(from) && super::raster::handles(to) {
        let image = super::raster::decode_image(from, input)?;
        if from == to {
            return Ok(input.to_vec());
        }
        return super::raster::encode_image(to, &image);
    }
    let value = parse_bytes(from, input)?;
    #[cfg(feature = "txt")]
    if matches!(from, Format::Docx | Format::Odt)
        && to == Format::Txt
        && let Some(text) = field(&value, "text").filter(|text| text.as_str().is_some())
    {
        return format_bytes(to, text);
    }
    if matches!(from, Format::Xlsx | Format::Ods) && matches!(to, Format::Csv | Format::Tsv) {
        return format_bytes(to, &workbook_to_table(&value)?);
    }
    format_bytes(to, &value)
}

/// Converts UTF-8 text directly from one supported format into another.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{convert_str, Format};
///
/// let yaml = convert_str(r#"{"name":"Alice"}"#, Format::Json, Format::Yaml)?;
/// assert!(yaml.contains("name: Alice"));
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn convert_str(input: &str, from: Format, to: Format) -> Result<String, ConvertError> {
    String::from_utf8(convert(from, to, input.as_bytes())?)
        .map_err(|error| ConvertError::structure(error.to_string()))
}

/// Parses raw bytes into [`OmniValue`], including binary-friendly inputs such as PDF.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{parse_bytes, Format};
///
/// let value = parse_bytes(Format::Json, br#"{"name":"Alice"}"#)?;
/// assert_eq!(value.type_name(), "map");
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn parse_bytes(fmt: Format, input: &[u8]) -> Result<OmniValue, ConvertError> {
    match fmt {
        #[cfg(feature = "png")]
        Format::Png => super::raster::decode_image(fmt, input).and_then(super::raster::to_value),
        #[cfg(feature = "jpeg")]
        Format::Jpeg => super::raster::decode_image(fmt, input).and_then(super::raster::to_value),
        #[cfg(feature = "webp")]
        Format::Webp => super::raster::decode_image(fmt, input).and_then(super::raster::to_value),
        #[cfg(feature = "mp3")]
        Format::Mp3 => crate::media::mp3::parse_omni(input),
        #[cfg(feature = "mp4")]
        Format::Mp4 => crate::media::mp4::parse_omni(input),
        #[cfg(feature = "mkv")]
        Format::Mkv => crate::media::mkv::parse_omni(input),
        #[cfg(feature = "obj")]
        Format::Obj => read_geometry(fmt, input).map(super::geometry::model_value),
        #[cfg(feature = "dxf")]
        Format::Dxf => read_geometry(fmt, input).map(super::geometry::model_value),
        #[cfg(feature = "docx")]
        Format::Docx => crate::desktop::docx::read(input),
        #[cfg(feature = "ods")]
        Format::Ods => crate::desktop::ods::read(input),
        #[cfg(feature = "odt")]
        Format::Odt => crate::desktop::odt::read(input),
        #[cfg(feature = "xlsx")]
        Format::Xlsx => crate::desktop::xlsx::read(input),
        Format::Csv => crate::desktop::csv::parser::parse_csv_omni(input),
        Format::Html => crate::desktop::html::parser::parse_html_omni(input),
        Format::Ini => crate::desktop::ini::parser::parse_ini_omni(input),
        Format::Json => crate::desktop::json::parser::parse_json_omni(input),
        Format::Markdown => crate::desktop::markdown::parser::parse_markdown_omni(input),
        #[cfg(feature = "pdf")]
        Format::Pdf => crate::desktop::pdf::reader::parse_pdf_omni(input),
        #[cfg(not(feature = "pdf"))]
        Format::Pdf => Err(pdf_feature_disabled()),
        Format::Toml => crate::desktop::toml::parser::parse_toml_omni(input),
        Format::Txt => crate::text::codec::parse(input),
        Format::Xml => crate::desktop::xml::parser::parse_xml_omni(input),
        Format::Yaml => crate::desktop::yaml::parser::parse_yaml_omni(input),
        #[cfg(feature = "pdml")]
        Format::Pdml => crate::desktop::pdml::parser::parse(input),
        #[cfg(feature = "flac")]
        Format::Flac => crate::media::flac::decode::parse_omni(input),
        #[cfg(feature = "wav")]
        Format::Wav => crate::media::wave::wave::parse(input),
        #[cfg(feature = "tsv")]
        Format::Tsv => crate::desktop::tsv::parse_tsv(input),
        #[cfg(feature = "stl")]
        Format::Stl => crate::mesh::stl::parser::parse_omni(input),
        _ => Err(super::format::unavailable(fmt, "read")),
    }
}

/// Performs fast validation on raw bytes for the chosen format.
pub fn validate_bytes(fmt: Format, input: &[u8]) -> Result<(), ConvertError> {
    match fmt {
        #[cfg(feature = "png")]
        Format::Png => super::raster::decode_image(fmt, input).map(|_| ()),
        #[cfg(feature = "jpeg")]
        Format::Jpeg => super::raster::decode_image(fmt, input).map(|_| ()),
        #[cfg(feature = "webp")]
        Format::Webp => super::raster::decode_image(fmt, input).map(|_| ()),
        #[cfg(feature = "mp3")]
        Format::Mp3 => crate::media::mp3::parse_omni(input).map(|_| ()),
        #[cfg(feature = "mp4")]
        Format::Mp4 => crate::media::mp4::parse_omni(input).map(|_| ()),
        #[cfg(feature = "mkv")]
        Format::Mkv => crate::media::mkv::parse_omni(input).map(|_| ()),
        #[cfg(feature = "obj")]
        Format::Obj => read_geometry(fmt, input).map(|_| ()),
        #[cfg(feature = "dxf")]
        Format::Dxf => read_geometry(fmt, input).map(|_| ()),
        #[cfg(feature = "docx")]
        Format::Docx => crate::desktop::docx::read(input).map(|_| ()),
        #[cfg(feature = "ods")]
        Format::Ods => crate::desktop::ods::read(input).map(|_| ()),
        #[cfg(feature = "odt")]
        Format::Odt => crate::desktop::odt::read(input).map(|_| ()),
        #[cfg(feature = "xlsx")]
        Format::Xlsx => crate::desktop::xlsx::read(input).map(|_| ()),
        Format::Csv => crate::desktop::csv::parser::validate_csv_omni(input),
        Format::Html => crate::desktop::html::parser::validate_html_omni(input),
        Format::Ini => crate::desktop::ini::parser::validate_ini_omni(input),
        Format::Json => crate::desktop::json::parser::validate_json_omni(input),
        Format::Markdown => crate::desktop::markdown::parser::validate_markdown_omni(input),
        #[cfg(feature = "pdf")]
        Format::Pdf => crate::desktop::pdf::reader::validate_pdf_omni(input),
        #[cfg(not(feature = "pdf"))]
        Format::Pdf => Err(pdf_feature_disabled()),
        Format::Toml => crate::desktop::toml::parser::validate_toml_omni(input),
        Format::Txt => crate::text::codec::validate(input),
        Format::Xml => crate::desktop::xml::parser::validate_xml_omni(input),
        Format::Yaml => crate::desktop::yaml::parser::validate_yaml_omni(input),
        #[cfg(feature = "pdml")]
        Format::Pdml => crate::desktop::pdml::parser::validate(input),
        #[cfg(feature = "flac")]
        Format::Flac => crate::media::flac::decode::validate_omni(input),
        #[cfg(feature = "aiff")]
        Format::Aiff => crate::media::aiff::parser::validate(input),
        #[cfg(feature = "wav")]
        Format::Wav => crate::media::wave::wave::validate(input),
        #[cfg(feature = "tsv")]
        Format::Tsv => crate::desktop::tsv::validate_tsv(input),
        #[cfg(feature = "stl")]
        Format::Stl => crate::mesh::stl::parser::validate_omni(input),
        _ => Err(super::format::unavailable(fmt, "read")),
    }
}

/// Renders an [`OmniValue`] into owned bytes for the requested format.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{format_bytes, parse, Format};
///
/// let value = parse(Format::Json, r#"{"name":"Alice"}"#)?;
/// let bytes = format_bytes(Format::Yaml, &value)?;
/// let text = String::from_utf8(bytes).expect("yaml output should be utf-8");
/// assert!(text.contains("name: Alice"));
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn format_bytes(fmt: Format, value: &OmniValue) -> Result<Vec<u8>, ConvertError> {
    match fmt {
        #[cfg(feature = "png")]
        Format::Png => {
            return super::raster::from_value(value)
                .and_then(|image| super::raster::encode_image(fmt, &image));
        }
        #[cfg(feature = "jpeg")]
        Format::Jpeg => {
            return super::raster::from_value(value)
                .and_then(|image| super::raster::encode_image(fmt, &image));
        }
        #[cfg(feature = "webp")]
        Format::Webp => {
            return super::raster::from_value(value)
                .and_then(|image| super::raster::encode_image(fmt, &image));
        }
        #[cfg(feature = "mp3")]
        Format::Mp3 => return crate::media::mp3::write_omni(value),
        #[cfg(feature = "mp4")]
        Format::Mp4 => return crate::media::mp4::write_omni(value),
        #[cfg(feature = "mkv")]
        Format::Mkv => return crate::media::mkv::write_omni(value),
        #[cfg(feature = "docx")]
        Format::Docx => return crate::desktop::docx::write(value),
        #[cfg(feature = "ods")]
        Format::Ods => return crate::desktop::ods::write(value),
        #[cfg(feature = "odt")]
        Format::Odt => return crate::desktop::odt::write(value),
        #[cfg(feature = "xlsx")]
        Format::Xlsx => return crate::desktop::xlsx::write(value),
        #[cfg(feature = "wav")]
        Format::Wav => return crate::media::wave::wave::write(value),
        #[cfg(feature = "flac")]
        Format::Flac => return crate::media::flac::writer::write_omni(value),
        #[cfg(feature = "stl")]
        Format::Stl => return crate::mesh::stl::writer::write_omni(value),
        _ => {}
    }
    serialize(fmt, value).map(|s| s.into_bytes())
}

/// Parses and re-renders text input into a normalized representation of the same format.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{normalize, Format};
///
/// let normalized = normalize(Format::Json, "{\"b\":true,\"a\":1}")?;
/// assert!(normalized.contains("\"a\""));
/// assert!(normalized.contains("\"b\""));
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn normalize(fmt: Format, input: &str) -> Result<String, ConvertError> {
    format_content(fmt, input)
}

/// Parses and re-renders raw bytes into normalized bytes of the same format.
pub fn normalize_bytes(fmt: Format, input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    convert(fmt, fmt, input)
}

/// Convenience helper that parses text and immediately serializes it back to the same format.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{format_content, Format};
///
/// let normalized = format_content(Format::Json, "{\"b\":true,\"a\":1}")?;
/// assert!(normalized.contains("\"a\""));
/// assert!(normalized.contains("\"b\""));
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn format_content(fmt: Format, input: &str) -> Result<String, ConvertError> {
    let value = parse(fmt, input)?;
    serialize(fmt, &value)
}

/// Reads all data from a [`Read`] source and parses it as the requested format.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{parse_reader, Format};
/// use std::io::Cursor;
///
/// let mut reader = Cursor::new(br#"{"hello":"world"}"#);
/// let value = parse_reader(Format::Json, &mut reader)?;
/// assert_eq!(value.type_name(), "map");
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn parse_reader<R: Read>(fmt: Format, reader: &mut R) -> Result<OmniValue, ConvertError> {
    let mut buf = Vec::new();
    reader
        .read_to_end(&mut buf)
        .map_err(|e| ConvertError::parse(e.to_string()))?;
    parse_bytes(fmt, &buf)
}

/// Serializes an [`OmniValue`] and writes it into an arbitrary [`Write`] sink.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{parse, write_writer, Format};
///
/// let value = parse(Format::Json, r#"{"name":"Alice"}"#)?;
/// let mut out = Vec::new();
/// write_writer(Format::Yaml, &value, &mut out)?;
///
/// let rendered = String::from_utf8(out).expect("yaml output should be utf-8");
/// assert!(rendered.contains("name: Alice"));
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn write_writer<W: Write>(
    fmt: Format,
    value: &OmniValue,
    writer: &mut W,
) -> Result<(), ConvertError> {
    let out = format_bytes(fmt, value)?;
    writer
        .write_all(&out)
        .map_err(|e| ConvertError::parse(e.to_string()))
}

/// Serializes an [`OmniValue`] and writes it directly to a filesystem path.
///
/// # Examples
///
/// ```no_run
/// use omnifile::api::{parse, write_file, Format};
/// use std::path::Path;
///
/// let value = parse(Format::Json, r#"{"name":"Alice"}"#)?;
/// write_file(Format::Yaml, &value, Path::new("output.yaml"))?;
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn write_file(
    fmt: Format,
    value: &OmniValue,
    path: &std::path::Path,
) -> Result<(), ConvertError> {
    let out = format_bytes(fmt, value)?;
    std::fs::write(path, out).map_err(|e| ConvertError::parse(e.to_string()))
}

/// Reads a source stream, converts it, and returns the rendered target bytes.
pub fn convert_reader<R: Read>(
    from: Format,
    to: Format,
    reader: &mut R,
) -> Result<Vec<u8>, ConvertError> {
    let mut buf = Vec::new();
    reader
        .read_to_end(&mut buf)
        .map_err(|e| ConvertError::parse(e.to_string()))?;
    convert(from, to, &buf)
}

/// Converts input bytes and streams the result into a [`Write`] target.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{convert_into_writer, Format};
///
/// let mut out = Vec::new();
/// convert_into_writer(
///     Format::Json,
///     Format::Yaml,
///     br#"{"name":"Alice"}"#,
///     &mut out,
/// )?;
///
/// let yaml = String::from_utf8(out).expect("yaml output should be utf-8");
/// assert!(yaml.contains("name: Alice"));
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn convert_into_writer<W: Write>(
    from: Format,
    to: Format,
    input: &[u8],
    writer: &mut W,
) -> Result<(), ConvertError> {
    let out = convert(from, to, input)?;
    writer
        .write_all(&out)
        .map_err(|e| ConvertError::parse(e.to_string()))
}

/// Reads a file, converts it between formats, and writes the result to another file.
pub fn convert_file(
    from: Format,
    to: Format,
    input_path: &std::path::Path,
    output_path: &std::path::Path,
) -> Result<(), ConvertError> {
    let input = std::fs::read(input_path).map_err(|e| ConvertError::parse(e.to_string()))?;
    let output = convert(from, to, &input)?;
    std::fs::write(output_path, output).map_err(|e| ConvertError::parse(e.to_string()))
}

/// Renders an [`OmniValue`] into a standalone HTML preview page.
pub fn render_page(value: &OmniValue) -> String {
    crate::desktop::html::writer::render_omni_page(value)
}

/// Validates a file from disk using the parser rules for the selected format.
pub fn validate_file(fmt: Format, path: &std::path::Path) -> Result<(), ConvertError> {
    let bytes = std::fs::read(path).map_err(|e| ConvertError::parse(e.to_string()))?;
    match fmt {
        Format::Csv => crate::desktop::csv::parser::validate_csv_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        Format::Html => crate::desktop::html::parser::validate_html_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        Format::Ini => crate::desktop::ini::parser::validate_ini_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        Format::Json => crate::desktop::json::parser::validate_json_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        Format::Markdown => crate::desktop::markdown::validate_md(&bytes)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "pdf")]
        Format::Pdf => crate::desktop::pdf::parser::validate_pdf_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        #[cfg(not(feature = "pdf"))]
        Format::Pdf => Err(pdf_feature_disabled()),
        Format::Txt => validate_bytes(fmt, &bytes),
        Format::Toml => crate::desktop::toml::parser::validate_toml_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        Format::Xml => crate::desktop::xml::parser::validate_xml_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        Format::Yaml => crate::desktop::yaml::parser::validate_yaml_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        _ => validate_bytes(fmt, &bytes),
    }
}

/// Reads and parses a file from disk into the shared [`OmniValue`] model.
pub fn parse_file(fmt: Format, path: &std::path::Path) -> Result<OmniValue, ConvertError> {
    let bytes = std::fs::read(path).map_err(|e| ConvertError::parse(e.to_string()))?;
    if let Format::Markdown = fmt {
        let node = crate::desktop::markdown::parser::parse_md_file(path).map_err(|e| {
            parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))
        })?;
        return Ok(crate::desktop::markdown::parser::convert_markdown_node(
            node,
        ));
    }
    parse_bytes(fmt, &bytes)
}

/// Parses text input while temporarily overriding the nesting-depth limit.
pub fn parse_max_depth(
    fmt: Format,
    input: &str,
    max_depth: usize,
) -> Result<OmniValue, ConvertError> {
    let bytes = input.as_bytes();
    match fmt {
        Format::Json => {
            crate::desktop::json::parser::JsonParser::new(bytes)
                .max_depth(max_depth)
                .parse()
                .map_err(|e| {
                    parse_error_with_context(fmt, bytes, e.offset, format!("{:?}", e.kind))
                })?;
        }
        Format::Html => {
            crate::desktop::html::parser::HtmlParser::new(bytes)
                .max_depth(max_depth)
                .parse()
                .map_err(|e| {
                    parse_error_with_context(fmt, bytes, e.offset, format!("{:?}", e.kind))
                })?;
        }
        Format::Xml => {
            crate::desktop::xml::parser::XmlParser::new(bytes)
                .max_depth(max_depth)
                .parse()
                .map_err(|e| {
                    parse_error_with_context(fmt, bytes, e.offset, format!("{:?}", e.kind))
                })?;
        }
        Format::Yaml => {
            crate::desktop::yaml::parser::YamlParser::new(bytes)
                .max_depth(max_depth)
                .parse()
                .map_err(|e| {
                    parse_error_with_context(fmt, bytes, e.offset, format!("{:?}", e.kind))
                })?;
        }
        Format::Markdown => {
            crate::desktop::markdown::parser::MdParser::new(bytes)
                .max_depth(max_depth)
                .parse()
                .map_err(|e| {
                    parse_error_with_context(fmt, bytes, e.offset, format!("{:?}", e.kind))
                })?;
        }
        Format::Toml => {
            let mut limits = crate::desktop::toml::parser::DEFAULT_TOML_LIMITS;
            limits.max_depth = max_depth;
            crate::desktop::toml::parser::TomlParser::new(bytes)
                .limits(limits)
                .parse()
                .map_err(|e| {
                    parse_error_with_context(fmt, bytes, e.offset, format!("{:?}", e.kind))
                })?;
        }
        _ => {}
    }
    parse(fmt, input)
}

/// Extracts short descriptive tags from a text input without converting it.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{describe, Format};
///
/// let tags = describe(Format::Json, r#"{"name":"Alice"}"#)?;
/// assert!(tags.iter().any(|tag| tag == "object"));
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn describe(fmt: Format, input: &str) -> Result<Vec<String>, ConvertError> {
    describe_bytes(fmt, input.as_bytes())
}

/// Extracts lightweight descriptive tags from raw bytes for the selected format.
pub fn describe_bytes(fmt: Format, input: &[u8]) -> Result<Vec<String>, ConvertError> {
    match fmt {
        #[cfg(feature = "png")]
        Format::Png => super::raster::decode_image(fmt, input).map(|img| {
            vec![
                format!("width={}", img.width),
                format!("height={}", img.height),
            ]
        }),
        #[cfg(feature = "jpeg")]
        Format::Jpeg => super::raster::decode_image(fmt, input).map(|img| {
            vec![
                format!("width={}", img.width),
                format!("height={}", img.height),
            ]
        }),
        #[cfg(feature = "webp")]
        Format::Webp => super::raster::decode_image(fmt, input).map(|img| {
            vec![
                format!("width={}", img.width),
                format!("height={}", img.height),
            ]
        }),
        #[cfg(feature = "mp3")]
        Format::Mp3 => crate::media::mp3::parse_omni(input).map(|_| vec!["mp3".into()]),
        #[cfg(feature = "mp4")]
        Format::Mp4 => crate::media::mp4::parse_omni(input).map(|_| vec!["mp4".into()]),
        #[cfg(feature = "mkv")]
        Format::Mkv => crate::media::mkv::parse_omni(input).map(|_| vec!["mkv".into()]),
        #[cfg(feature = "docx")]
        Format::Docx => crate::desktop::docx::read(input).map(|_| vec!["docx".to_owned()]),
        #[cfg(feature = "ods")]
        Format::Ods => crate::desktop::ods::read(input).map(|_| vec!["ods".to_owned()]),
        #[cfg(feature = "odt")]
        Format::Odt => crate::desktop::odt::read(input).map(|_| vec!["odt".to_owned()]),
        #[cfg(feature = "xlsx")]
        Format::Xlsx => crate::desktop::xlsx::read(input).map(|_| vec!["xlsx".to_owned()]),
        Format::Csv => crate::desktop::csv::parser::describe_omni(input),
        Format::Html => crate::desktop::html::parser::describe_omni(input),
        Format::Ini => crate::desktop::ini::parser::describe_omni(input),
        Format::Json => crate::desktop::json::parser::describe_omni(input),
        Format::Markdown => crate::desktop::markdown::parser::describe_omni(input),
        #[cfg(feature = "pdf")]
        Format::Pdf => {
            let doc = crate::desktop::pdf::parse_pdf(input).map_err(|e| {
                parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))
            })?;
            Ok(crate::desktop::pdf::parser::describe_tags(doc))
        }
        #[cfg(not(feature = "pdf"))]
        Format::Pdf => Err(pdf_feature_disabled()),
        Format::Txt => crate::text::codec::describe(input),
        Format::Toml => crate::desktop::toml::parser::describe_omni(input),
        Format::Xml => crate::desktop::xml::parser::describe_omni(input),
        Format::Yaml => crate::desktop::yaml::parser::describe_omni(input),
        #[cfg(feature = "pdml")]
        Format::Pdml => crate::desktop::pdml::parser::describe(input),
        #[cfg(feature = "wav")]
        Format::Wav => {
            crate::media::wave::wave::validate(input).map(|_| vec!["riff-wave-pcm".to_owned()])
        }
        #[cfg(feature = "tsv")]
        Format::Tsv => crate::desktop::tsv::validate_tsv(input).map(|_| vec!["tsv".to_owned()]),
        #[cfg(feature = "stl")]
        Format::Stl => {
            crate::mesh::stl::parser::validate_omni(input).map(|_| vec!["stl".to_owned()])
        }
        #[cfg(feature = "aiff")]
        Format::Aiff => crate::media::aiff::parser::describe(input),
        #[cfg(feature = "flac")]
        Format::Flac => {
            let info = crate::media::flac::inspect_flac(input)?;
            Ok(vec![
                format!("sample_rate={}", info.sample_rate),
                format!("channels={}", info.channels),
                format!("bits_per_sample={}", info.bits_per_sample),
            ])
        }
        _ => Err(super::format::unavailable(fmt, "read")),
    }
}

/// Reads a file from disk and extracts its lightweight descriptive tags.
pub fn describe_file(fmt: Format, path: &std::path::Path) -> Result<Vec<String>, ConvertError> {
    let bytes = std::fs::read(path).map_err(|e| ConvertError::parse(e.to_string()))?;
    describe_bytes(fmt, &bytes)
}

/// Performs stronger semantic validation than [`validate`], including extra format-specific checks.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{strict_validate, Format};
///
/// strict_validate(Format::Json, r#"{"name":"Alice"}"#)?;
/// assert!(strict_validate(Format::Json, r#"{"name":"Alice","name":"Bob"}"#).is_err());
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn strict_validate(fmt: Format, input: &str) -> Result<(), ConvertError> {
    strict_validate_bytes(fmt, input.as_bytes())
}

/// Performs the stricter semantic validation pass on raw bytes.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::{strict_validate_bytes, Format};
///
/// strict_validate_bytes(Format::Json, br#"{"name":"Alice"}"#)?;
/// assert!(strict_validate_bytes(Format::Json, br#"{"name":"Alice","name":"Bob"}"#).is_err());
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn strict_validate_bytes(fmt: Format, input: &[u8]) -> Result<(), ConvertError> {
    match fmt {
        #[cfg(feature = "png")]
        Format::Png => super::raster::decode_image(fmt, input).map(|_| ()),
        #[cfg(feature = "jpeg")]
        Format::Jpeg => super::raster::decode_image(fmt, input).map(|_| ()),
        #[cfg(feature = "webp")]
        Format::Webp => super::raster::decode_image(fmt, input).map(|_| ()),
        #[cfg(feature = "mp3")]
        Format::Mp3 => crate::media::mp3::parse_omni(input).map(|_| ()),
        #[cfg(feature = "mp4")]
        Format::Mp4 => crate::media::mp4::parse_omni(input).map(|_| ()),
        #[cfg(feature = "mkv")]
        Format::Mkv => crate::media::mkv::parse_omni(input).map(|_| ()),
        #[cfg(feature = "obj")]
        Format::Obj => read_geometry(fmt, input).map(|_| ()),
        #[cfg(feature = "dxf")]
        Format::Dxf => read_geometry(fmt, input).map(|_| ()),
        #[cfg(feature = "docx")]
        Format::Docx => crate::desktop::docx::read(input).map(|_| ()),
        #[cfg(feature = "ods")]
        Format::Ods => crate::desktop::ods::read(input).map(|_| ()),
        #[cfg(feature = "odt")]
        Format::Odt => crate::desktop::odt::read(input).map(|_| ()),
        #[cfg(feature = "xlsx")]
        Format::Xlsx => crate::desktop::xlsx::read(input).map(|_| ()),
        Format::Csv => crate::desktop::csv::parser::strict_validate_csv(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        Format::Html => crate::desktop::html::parser::strict_validate_html(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        Format::Ini => crate::desktop::ini::parser::strict_validate_ini(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        Format::Json => crate::desktop::json::parser::strict_validate_json(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        Format::Markdown => crate::desktop::markdown::parser::strict_validate_md(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "pdf")]
        Format::Pdf => crate::desktop::pdf::parser::strict_validate_pdf(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        #[cfg(not(feature = "pdf"))]
        Format::Pdf => Err(pdf_feature_disabled()),
        Format::Txt => validate_bytes(fmt, input),
        Format::Toml => crate::desktop::toml::parser::strict_validate_toml(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        Format::Xml => crate::desktop::xml::parser::strict_validate_xml(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        Format::Yaml => crate::desktop::yaml::parser::strict_validate_yaml(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "pdml")]
        Format::Pdml => crate::desktop::pdml::parser::validate(input),
        #[cfg(feature = "flac")]
        Format::Flac => crate::media::flac::decode::validate_omni(input),
        #[cfg(feature = "aiff")]
        Format::Aiff => crate::media::aiff::parser::validate(input),
        #[cfg(feature = "wav")]
        Format::Wav => crate::media::wave::wave::validate(input),
        #[cfg(feature = "tsv")]
        Format::Tsv => crate::desktop::tsv::validate_tsv(input),
        #[cfg(feature = "stl")]
        Format::Stl => crate::mesh::stl::parser::validate_omni(input),
        _ => Err(super::format::unavailable(fmt, "read")),
    }
}

/// Reads a file from disk and runs the stricter semantic validation pass.
pub fn strict_validate_file(fmt: Format, path: &std::path::Path) -> Result<(), ConvertError> {
    let bytes = std::fs::read(path).map_err(|e| ConvertError::parse(e.to_string()))?;
    strict_validate_bytes(fmt, &bytes)
}

#[cfg(not(feature = "pdf"))]
fn pdf_feature_disabled() -> ConvertError {
    ConvertError::parse("PDF support is disabled in this build (the \"pdf\" feature is off)")
}

/// Parses YAML into an owned JSON-compatible value tree.
pub fn parse_yaml_document(bytes: &[u8]) -> Result<crate::desktop::json::document::Value, String> {
    parse_bytes(Format::Yaml, bytes)
        .map_err(|error| error.to_string())
        .and_then(crate::desktop::json::document::value::from_yaml_value)
}

#[cfg(feature = "pdf")]
/// Lists asset identifiers needed by an image-aware conversion route.
pub fn conversion_image_references(
    from: Format,
    to: Format,
    input: &[u8],
) -> Result<Vec<String>, ConvertError> {
    if (from, to) != (Format::Markdown, Format::Pdf) {
        return Err(ConvertError::unsupported());
    }
    let node = crate::desktop::markdown::parser::parse_rich_source(input)?;
    let mut refs = Vec::new();
    crate::desktop::markdown::parser::collect_image_references(&node, &mut refs);
    refs.sort();
    refs.dedup();
    crate::desktop::pdf::writer::layout::render::validate_image_references(&refs)?;
    Ok(refs)
}

#[cfg(feature = "pdf")]
/// Converts a document using explicitly supplied JPEG assets. No URLs are fetched.
pub fn convert_with_pdf_images(
    from: Format,
    to: Format,
    input: &[u8],
    assets: &[PdfImageAsset<'_>],
) -> Result<Vec<u8>, ConvertError> {
    if (from, to) != (Format::Markdown, Format::Pdf) {
        return Err(ConvertError::unsupported());
    }
    crate::desktop::pdf::writer::layout::render::render(
        &crate::desktop::markdown::value::to_rich_text(
            crate::desktop::markdown::parser::parse_rich_source(input)?,
        ),
        assets,
    )
}

#[cfg(feature = "pdf")]
/// Extracts PDF text, using OCR only for pages without embedded text.
pub fn convert_pdf_with_ocr(
    input: &[u8],
    to: Format,
    languages: &str,
) -> Result<Vec<u8>, ConvertError> {
    if to == Format::Pdf {
        return Err(ConvertError::unsupported());
    }
    let (doc, text) = crate::desktop::pdf::reader::ocr::read_with_ocr(input, languages)?;
    format_bytes(to, &crate::desktop::pdf::reader::summary(doc, text))
}

#[cfg(any(
    feature = "brep",
    feature = "dxf",
    feature = "iges",
    feature = "parasolid",
    feature = "step",
    feature = "fbx",
    feature = "glb",
    feature = "gltf",
    feature = "obj",
    feature = "ply",
    feature = "stl",
    feature = "three_mf"
))]
fn read_geometry(
    fmt: Format,
    input: &[u8],
) -> Result<super::geometry::GeometryDocument, ConvertError> {
    match fmt {
        #[cfg(feature = "obj")]
        Format::Obj => {
            crate::mesh::obj::read(input).map_err(|err| ConvertError::parse(err.to_string()))
        }
        #[cfg(feature = "dxf")]
        Format::Dxf => {
            crate::cao::dxf::read(input).map_err(|err| ConvertError::parse(err.to_string()))
        }
        #[cfg(feature = "stl")]
        Format::Stl => crate::mesh::stl::parser::read_geometry(input),
        #[cfg(feature = "glb")]
        Format::Glb => {
            crate::mesh::glb::read_geometry(input).map_err(|e| ConvertError::parse(e.to_string()))
        }
        #[cfg(feature = "ply")]
        Format::Ply => {
            crate::mesh::ply::read_geometry(input).map_err(|e| ConvertError::parse(e.to_string()))
        }
        _ => Err(super::format::unavailable(fmt, "read")),
    }
}

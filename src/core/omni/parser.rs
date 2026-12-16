use super::codec;
use super::errors::ConvertError;
use super::errors::parse_error_with_context;
use super::renderer::{node_count, value_depth};
use super::value::OmniValue;
use std::io::{Read, Write};

pub use super::format::Format;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalysisReport {
    pub format: Format,
    pub input_size: usize,
    pub is_binary: bool,
    pub valid: bool,
    pub strict_valid: bool,
    pub root_kind: Option<&'static str>,
    pub depth: Option<usize>,
    pub node_count: Option<usize>,
    pub tags: Vec<String>,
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

pub fn analyze(fmt: Format, input: &str) -> Result<AnalysisReport, ConvertError> {
    analyze_bytes(fmt, input.as_bytes())
}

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

pub fn analyze_file(fmt: Format, path: &std::path::Path) -> Result<AnalysisReport, ConvertError> {
    let bytes = std::fs::read(path).map_err(|e| ConvertError::parse(e.to_string()))?;
    analyze_bytes(fmt, &bytes)
}

pub fn parse(fmt: Format, input: &str) -> Result<OmniValue, ConvertError> {
    parse_bytes(fmt, input.as_bytes())
}

pub fn validate(fmt: Format, input: &str) -> Result<(), ConvertError> {
    validate_bytes(fmt, input.as_bytes())
}

pub fn render(fmt: Format, value: &OmniValue) -> Result<String, ConvertError> {
    codec::write_text(fmt, value)
}

pub fn serialize(fmt: Format, value: &OmniValue) -> Result<String, ConvertError> {
    render(fmt, value)
}

pub(crate) fn convert_bytes(
    from: Format,
    to: Format,
    input: &[u8],
) -> Result<Vec<u8>, ConvertError> {
    super::converter::convert(from, to, input)
}

pub fn parse_bytes(fmt: Format, input: &[u8]) -> Result<OmniValue, ConvertError> {
    codec::read(fmt, input)
}

pub fn validate_bytes(fmt: Format, input: &[u8]) -> Result<(), ConvertError> {
    codec::validate(fmt, input)
}

pub fn format_bytes(fmt: Format, value: &OmniValue) -> Result<Vec<u8>, ConvertError> {
    codec::write(fmt, value)
}

pub fn normalize(fmt: Format, input: &str) -> Result<String, ConvertError> {
    format_content(fmt, input)
}

pub fn normalize_bytes(fmt: Format, input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    convert_bytes(fmt, fmt, input)
}

pub fn format_content(fmt: Format, input: &str) -> Result<String, ConvertError> {
    let value = parse(fmt, input)?;
    serialize(fmt, &value)
}

pub fn parse_reader<R: Read>(fmt: Format, reader: &mut R) -> Result<OmniValue, ConvertError> {
    super::reader::parse_reader(fmt, reader)
}

pub fn write_writer<W: Write>(
    fmt: Format,
    value: &OmniValue,
    writer: &mut W,
) -> Result<(), ConvertError> {
    super::writer::write_value(fmt, value, writer)
}

pub fn write_file(
    fmt: Format,
    value: &OmniValue,
    path: &std::path::Path,
) -> Result<(), ConvertError> {
    super::writer::write_file(fmt, value, path)
}

#[cfg(feature = "html")]
pub fn render_page(value: &OmniValue) -> String {
    crate::desktop::html::writer::render_omni_page(value)
}

pub fn validate_file(fmt: Format, path: &std::path::Path) -> Result<(), ConvertError> {
    #[cfg(feature = "txt")]
    if fmt == Format::Txt {
        return crate::desktop::txt::reader::validate_file(path);
    }
    let bytes = std::fs::read(path).map_err(|e| ConvertError::parse(e.to_string()))?;
    match fmt {
        #[cfg(feature = "csv")]
        Format::Csv => crate::desktop::csv::parser::validate_csv_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "html")]
        Format::Html => crate::desktop::html::parser::validate_html_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "ini")]
        Format::Ini => crate::desktop::ini::parser::validate_ini_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "json")]
        Format::Json => crate::desktop::json::parser::validate_json_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "markdown")]
        Format::Markdown => crate::desktop::markdown::validate_md(&bytes)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "pdf")]
        Format::Pdf => crate::desktop::pdf::parser::validate_pdf_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        #[cfg(not(feature = "pdf"))]
        Format::Pdf => Err(pdf_feature_disabled()),
        #[cfg(feature = "txt")]
        Format::Txt => validate_bytes(fmt, &bytes),
        #[cfg(feature = "toml")]
        Format::Toml => crate::desktop::toml::parser::validate_toml_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "xml")]
        Format::Xml => crate::desktop::xml::parser::validate_xml_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "yaml")]
        Format::Yaml => crate::desktop::yaml::parser::validate_yaml_file(path)
            .map_err(|e| parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))),
        _ => validate_bytes(fmt, &bytes),
    }
}

pub fn parse_file(fmt: Format, path: &std::path::Path) -> Result<OmniValue, ConvertError> {
    #[cfg(feature = "markdown")]
    if let Format::Markdown = fmt {
        let bytes = std::fs::read(path).map_err(|e| ConvertError::parse(e.to_string()))?;
        let node = crate::desktop::markdown::parser::parse_md_file(path).map_err(|e| {
            parse_error_with_context(fmt, &bytes, e.offset, format!("{:?}", e.kind))
        })?;
        return Ok(crate::desktop::markdown::parser::convert_markdown_node(
            node,
        ));
    }
    super::reader::read_file(fmt, path)
}

pub fn parse_max_depth(
    fmt: Format,
    input: &str,
    max_depth: usize,
) -> Result<OmniValue, ConvertError> {
    let bytes = input.as_bytes();
    #[cfg(omni_code)]
    if fmt.is_code() {
        return super::sitter::parser::read(fmt, bytes, max_depth);
    }
    match fmt {
        #[cfg(feature = "json")]
        Format::Json => {
            crate::desktop::json::parser::JsonParser::new(bytes)
                .max_depth(max_depth)
                .parse()
                .map_err(|e| {
                    parse_error_with_context(fmt, bytes, e.offset, format!("{:?}", e.kind))
                })?;
            parse_bytes(fmt, bytes)
        }
        #[cfg(feature = "html")]
        Format::Html => {
            crate::desktop::html::parser::HtmlParser::new(bytes)
                .max_depth(max_depth)
                .parse()
                .map_err(|e| {
                    parse_error_with_context(fmt, bytes, e.offset, format!("{:?}", e.kind))
                })?;
            parse_bytes(fmt, bytes)
        }
        #[cfg(feature = "xml")]
        Format::Xml => {
            crate::desktop::xml::parser::XmlParser::new(bytes)
                .max_depth(max_depth)
                .parse()
                .map_err(|e| {
                    parse_error_with_context(fmt, bytes, e.offset, format!("{:?}", e.kind))
                })?;
            parse_bytes(fmt, bytes)
        }
        #[cfg(feature = "yaml")]
        Format::Yaml => {
            crate::desktop::yaml::parser::YamlParser::new(bytes)
                .max_depth(max_depth)
                .parse()
                .map_err(|e| {
                    parse_error_with_context(fmt, bytes, e.offset, format!("{:?}", e.kind))
                })?;
            parse_bytes(fmt, bytes)
        }
        #[cfg(feature = "markdown")]
        Format::Markdown => {
            crate::desktop::markdown::parser::MdParser::new(bytes)
                .max_depth(max_depth)
                .parse()
                .map_err(|e| {
                    parse_error_with_context(fmt, bytes, e.offset, format!("{:?}", e.kind))
                })?;
            parse_bytes(fmt, bytes)
        }
        #[cfg(feature = "toml")]
        Format::Toml => {
            let mut limits = crate::desktop::toml::parser::DEFAULT_TOML_LIMITS;
            limits.max_depth = max_depth;
            crate::desktop::toml::parser::TomlParser::new(bytes)
                .limits(limits)
                .parse()
                .map_err(|e| {
                    parse_error_with_context(fmt, bytes, e.offset, format!("{:?}", e.kind))
                })?;
            parse_bytes(fmt, bytes)
        }
        format => {
            let value = parse_bytes(format, bytes)?;
            if value_depth(&value).saturating_sub(1) > max_depth {
                return Err(parse_error_with_context(
                    format,
                    bytes,
                    0,
                    "document exceeds maximum depth",
                ));
            }
            Ok(value)
        }
    }
}

pub fn describe(fmt: Format, input: &str) -> Result<Vec<String>, ConvertError> {
    describe_bytes(fmt, input.as_bytes())
}

pub fn describe_bytes(fmt: Format, input: &[u8]) -> Result<Vec<String>, ConvertError> {
    #[cfg(omni_code)]
    if fmt.is_code() {
        return super::sitter::parser::describe(fmt, input);
    }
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
        #[cfg(feature = "tiff")]
        Format::Tiff => super::raster::decode_image(fmt, input).map(|image| {
            vec![
                format!("width={}", image.width),
                format!("height={}", image.height),
            ]
        }),
        Format::Aac
        | Format::M4a
        | Format::Mov
        | Format::Ogg
        | Format::Opus
        | Format::Webm
        | Format::Svg
            if fmt.enabled() =>
        {
            super::codec::validate(fmt, input).map(|()| vec![fmt.as_str().into()])
        }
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
        #[cfg(feature = "csv")]
        Format::Csv => crate::desktop::csv::parser::describe_omni(input),
        #[cfg(feature = "html")]
        Format::Html => crate::desktop::html::parser::describe_omni(input),
        #[cfg(feature = "ini")]
        Format::Ini => crate::desktop::ini::parser::describe_omni(input),
        #[cfg(feature = "json")]
        Format::Json => crate::desktop::json::parser::describe_omni(input),
        #[cfg(feature = "markdown")]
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
        #[cfg(feature = "txt")]
        Format::Txt => crate::desktop::txt::parser::describe(input),
        #[cfg(feature = "toml")]
        Format::Toml => crate::desktop::toml::parser::describe_omni(input),
        #[cfg(feature = "xml")]
        Format::Xml => crate::desktop::xml::parser::describe_omni(input),
        #[cfg(feature = "yaml")]
        Format::Yaml => crate::desktop::yaml::parser::describe_omni(input),
        #[cfg(feature = "pdml")]
        Format::Pdml => crate::desktop::pdml::parser::describe(input),
        #[cfg(feature = "wav")]
        Format::Wav => {
            crate::media::wave::codec::validate(input)?;
            Ok(vec!["riff-wave-pcm".to_owned()])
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

pub fn describe_file(fmt: Format, path: &std::path::Path) -> Result<Vec<String>, ConvertError> {
    let bytes = std::fs::read(path).map_err(|e| ConvertError::parse(e.to_string()))?;
    describe_bytes(fmt, &bytes)
}

pub fn strict_validate(fmt: Format, input: &str) -> Result<(), ConvertError> {
    strict_validate_bytes(fmt, input.as_bytes())
}

pub fn strict_validate_bytes(fmt: Format, input: &[u8]) -> Result<(), ConvertError> {
    #[cfg(omni_code)]
    if fmt.is_code() {
        return super::sitter::parser::validate(fmt, input);
    }
    match fmt {
        Format::Aac
        | Format::M4a
        | Format::Mov
        | Format::Ogg
        | Format::Opus
        | Format::Webm
        | Format::Svg
        | Format::Tiff
            if fmt.enabled() =>
        {
            super::codec::validate(fmt, input)
        }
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
        Format::Obj => super::geometry::read_geometry(fmt, input).map(|_| ()),
        #[cfg(feature = "dxf")]
        Format::Dxf => super::geometry::read_geometry(fmt, input).map(|_| ()),
        #[cfg(feature = "docx")]
        Format::Docx => crate::desktop::docx::read(input).map(|_| ()),
        #[cfg(feature = "ods")]
        Format::Ods => crate::desktop::ods::read(input).map(|_| ()),
        #[cfg(feature = "odt")]
        Format::Odt => crate::desktop::odt::read(input).map(|_| ()),
        #[cfg(feature = "xlsx")]
        Format::Xlsx => crate::desktop::xlsx::read(input).map(|_| ()),
        #[cfg(feature = "csv")]
        Format::Csv => crate::desktop::csv::parser::strict_validate_csv(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "html")]
        Format::Html => crate::desktop::html::parser::strict_validate_html(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "ini")]
        Format::Ini => crate::desktop::ini::parser::strict_validate_ini(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "json")]
        Format::Json => crate::desktop::json::parser::strict_validate_json(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "markdown")]
        Format::Markdown => crate::desktop::markdown::parser::strict_validate_md(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "pdf")]
        Format::Pdf => crate::desktop::pdf::parser::strict_validate_pdf(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        #[cfg(not(feature = "pdf"))]
        Format::Pdf => Err(pdf_feature_disabled()),
        #[cfg(feature = "txt")]
        Format::Txt => validate_bytes(fmt, input),
        #[cfg(feature = "toml")]
        Format::Toml => crate::desktop::toml::parser::strict_validate_toml(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "xml")]
        Format::Xml => crate::desktop::xml::parser::strict_validate_xml(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "yaml")]
        Format::Yaml => crate::desktop::yaml::parser::strict_validate_yaml(input)
            .map_err(|e| parse_error_with_context(fmt, input, e.offset, format!("{:?}", e.kind))),
        #[cfg(feature = "pdml")]
        Format::Pdml => crate::desktop::pdml::parser::validate(input),
        #[cfg(feature = "flac")]
        Format::Flac => crate::media::flac::decode::validate_omni(input),
        #[cfg(feature = "aiff")]
        Format::Aiff => crate::media::aiff::parser::validate(input),
        #[cfg(feature = "wav")]
        Format::Wav => crate::media::wave::codec::validate(input),
        #[cfg(feature = "tsv")]
        Format::Tsv => crate::desktop::tsv::validate_tsv(input),
        #[cfg(feature = "stl")]
        Format::Stl => crate::mesh::stl::parser::validate_omni(input),
        _ => Err(super::format::unavailable(fmt, "read")),
    }
}

pub fn strict_validate_file(fmt: Format, path: &std::path::Path) -> Result<(), ConvertError> {
    #[cfg(feature = "txt")]
    if fmt == Format::Txt {
        return crate::desktop::txt::reader::validate_file(path);
    }
    let bytes = std::fs::read(path).map_err(|e| ConvertError::parse(e.to_string()))?;
    strict_validate_bytes(fmt, &bytes)
}

#[cfg(not(feature = "pdf"))]
pub(super) fn pdf_feature_disabled() -> ConvertError {
    ConvertError::parse("PDF support is disabled in this build (the \"pdf\" feature is off)")
}

#[cfg(feature = "yaml")]
pub fn parse_yaml_document(bytes: &[u8]) -> Result<crate::desktop::json::document::Value, String> {
    parse_bytes(Format::Yaml, bytes)
        .map_err(|error| error.to_string())
        .and_then(crate::desktop::json::document::value::from_yaml_value)
}

#[cfg(feature = "pdf")]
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
    if refs.len() > crate::desktop::pdf::layout::compose::MAX_IMAGES {
        return Err(ConvertError::structure(
            "Markdown exceeds the 32-image export limit",
        ));
    }
    Ok(refs)
}

#[cfg(feature = "pdf")]
pub fn read_pdf_layout(input: &[u8]) -> Result<OmniValue, ConvertError> {
    use crate::desktop::pdf::{layout::page::Page, reader::extract::read_layout};
    fn map(fields: impl IntoIterator<Item = (&'static str, OmniValue)>) -> OmniValue {
        OmniValue::Map(
            fields
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value))
                .collect(),
        )
    }
    fn array<const N: usize>(values: [f64; N]) -> OmniValue {
        OmniValue::Array(values.into_iter().map(OmniValue::Float).collect())
    }
    let pages = read_layout(input).map_err(|error| {
        let pos = error.line_column(input);
        ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
    })?;
    Ok(map([(
        "pages",
        OmniValue::Array(
            pages
                .into_iter()
                .map(
                    |Page {
                         bounds,
                         text,
                         images,
                     }| {
                        map([
                            (
                                "media_box",
                                bounds.map_or(OmniValue::Null, |rect| array(rect.0)),
                            ),
                            (
                                "text_runs",
                                OmniValue::Array(
                                    text.into_iter()
                                        .map(|run| {
                                            map([
                                                ("text", OmniValue::String(run.text)),
                                                (
                                                    "origin",
                                                    run.origin.map_or(OmniValue::Null, |p| {
                                                        array([p.x, p.y])
                                                    }),
                                                ),
                                            ])
                                        })
                                        .collect(),
                                ),
                            ),
                            (
                                "images",
                                OmniValue::Array(
                                    images
                                        .into_iter()
                                        .map(|image| {
                                            map([
                                                ("name", OmniValue::String(image.name)),
                                                ("matrix", array(image.matrix.0)),
                                                (
                                                    "bounds",
                                                    image
                                                        .matrix
                                                        .image_bounds()
                                                        .map_or(OmniValue::Null, |rect| {
                                                            array(rect.0)
                                                        }),
                                                ),
                                            ])
                                        })
                                        .collect(),
                                ),
                            ),
                        ])
                    },
                )
                .collect(),
        ),
    )]))
}

//! Helper utilities for rendering, classifying, and inspecting [`OmniValue`] trees.

use super::errors::ConvertError;
use super::parser::Format;
use super::value::OmniValue;

/// Returns `true` when the value is a scalar leaf node.
pub fn is_scalar(value: &OmniValue) -> bool {
    matches!(
        value,
        OmniValue::Null
            | OmniValue::Bool(_)
            | OmniValue::Integer(_)
            | OmniValue::Float(_)
            | OmniValue::String(_)
    )
}

/// Returns `true` when the value is a non-scalar container such as an array, map, or table.
pub fn is_container(value: &OmniValue) -> bool {
    !is_scalar(value)
}

/// Returns `true` when the value carries no meaningful payload.
pub fn is_empty(value: &OmniValue) -> bool {
    match value {
        OmniValue::Null => true,
        OmniValue::String(text) => text.is_empty(),
        OmniValue::Array(items) => items.is_empty(),
        OmniValue::Map(entries) => entries.is_empty(),
        OmniValue::Table { headers, rows } => headers.is_empty() && rows.is_empty(),
        _ => false,
    }
}

/// Counts the total number of nodes contained in a value tree.
pub fn node_count(value: &OmniValue) -> usize {
    match value {
        OmniValue::Null
        | OmniValue::Bool(_)
        | OmniValue::Integer(_)
        | OmniValue::Float(_)
        | OmniValue::String(_) => 1,
        OmniValue::Array(items) => 1 + items.iter().map(node_count).sum::<usize>(),
        OmniValue::Map(entries) => {
            1 + entries
                .iter()
                .map(|(_, entry)| node_count(entry))
                .sum::<usize>()
        }
        OmniValue::Table { rows, .. } => {
            1 + rows
                .iter()
                .map(|row| row.iter().map(node_count).sum::<usize>())
                .sum::<usize>()
        }
    }
}

/// Computes the maximum structural nesting depth of a value tree.
pub fn value_depth(value: &OmniValue) -> usize {
    match value {
        OmniValue::Null
        | OmniValue::Bool(_)
        | OmniValue::Integer(_)
        | OmniValue::Float(_)
        | OmniValue::String(_) => 1,
        OmniValue::Array(items) => 1 + items.iter().map(value_depth).max().unwrap_or(0),
        OmniValue::Map(entries) => {
            1 + entries
                .iter()
                .map(|(_, entry)| value_depth(entry))
                .max()
                .unwrap_or(0)
        }
        OmniValue::Table { rows, .. } => {
            1 + rows
                .iter()
                .flat_map(|row| row.iter().map(value_depth))
                .max()
                .unwrap_or(0)
        }
    }
}

pub(crate) fn sorted_entries(entries: &[(String, OmniValue)]) -> Vec<(&String, &OmniValue)> {
    let mut sorted: Vec<(&String, &OmniValue)> =
        entries.iter().map(|(key, value)| (key, value)).collect();
    sorted.sort_by_key(|(left, _)| *left);
    sorted
}

/// Produces a compact, human-readable summary string for a value.
pub fn compact_string(value: &OmniValue) -> String {
    match value {
        OmniValue::Null => "null".to_owned(),
        OmniValue::Bool(boolean) => boolean.to_string(),
        OmniValue::Integer(integer) => integer.to_string(),
        OmniValue::Float(float) => {
            if float.is_finite() {
                float.to_string()
            } else if float.is_nan() {
                "nan".to_owned()
            } else if *float > 0.0 {
                "inf".to_owned()
            } else {
                "-inf".to_owned()
            }
        }
        OmniValue::String(text) => text.clone(),
        OmniValue::Array(items) => {
            let mut out = String::from("[");
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                out.push_str(&compact_string(item));
            }
            out.push(']');
            out
        }
        OmniValue::Map(entries) => {
            let mut out = String::from("{");
            for (index, (key, entry)) in sorted_entries(entries).into_iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                out.push_str(key);
                out.push_str(": ");
                out.push_str(&compact_string(entry));
            }
            out.push('}');
            out
        }
        OmniValue::Table { headers, rows } => {
            let mut out = String::from("table(");
            out.push_str("headers=[");
            for (index, header) in headers.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                out.push_str(header);
            }
            out.push_str("], rows=");
            out.push_str(&rows.len().to_string());
            out.push(')');
            out
        }
    }
}

pub(crate) fn write_omni(fmt: Format, value: &OmniValue) -> Result<String, ConvertError> {
    match fmt {
        Format::Png | Format::Jpeg | Format::Webp | Format::Mp3 | Format::Mp4 | Format::Mkv
            if fmt.enabled() =>
        {
            Err(ConvertError::structure(
                "binary media output requires format_bytes or convert",
            ))
        }
        Format::Docx | Format::Odt | Format::Ods | Format::Xlsx if fmt.enabled() => Err(
            ConvertError::structure("binary office documents require format_bytes or convert"),
        ),
        Format::Csv => crate::desktop::csv::writer::write_csv_omni(value),
        Format::Html => crate::desktop::html::writer::write_html_omni(value),
        Format::Ini => crate::desktop::ini::writer::write_ini_omni(value),
        Format::Json => crate::desktop::json::writer::write_json_omni(value),
        Format::Markdown => crate::desktop::markdown::writer::write_markdown_omni(value),
        #[cfg(feature = "pdf")]
        Format::Pdf => crate::desktop::pdf::writer::write_pdf_omni(value),
        #[cfg(not(feature = "pdf"))]
        Format::Pdf => {
            let _ = value;
            Err(ConvertError::parse(
                "PDF support is disabled in this build (the \"pdf\" feature is off)".to_owned(),
            ))
        }
        Format::Toml => crate::desktop::toml::writer::write_toml_omni(value),
        Format::Txt => crate::text::codec::write(value),
        Format::Xml => crate::desktop::xml::writer::write_xml_omni(value),
        Format::Yaml => crate::desktop::yaml::writer::write_yaml_omni(value),
        #[cfg(feature = "pdml")]
        Format::Pdml => crate::desktop::pdml::parser::write(value),
        #[cfg(feature = "wav")]
        Format::Wav => Err(crate::media::wave::wave::text_error()),
        #[cfg(feature = "flac")]
        Format::Flac => Err(crate::media::flac::writer::text_error()),
        #[cfg(feature = "aiff")]
        Format::Aiff => Err(crate::media::aiff::parser::text_error()),
        #[cfg(feature = "tsv")]
        Format::Tsv => crate::desktop::tsv::write_tsv(value),
        #[cfg(feature = "stl")]
        Format::Stl => Err(crate::mesh::stl::writer::text_error()),
        _ => Err(super::format::unavailable(fmt, "write")),
    }
}

/// Renders the supported Markdown subset to an escaped HTML fragment.
pub fn render_md_html(source: &str) -> String {
    let mut out = String::new();
    if let Ok(doc) = crate::desktop::markdown::parse_md(source.as_bytes()) {
        crate::desktop::html::writer::render_rich_fragment(
            &mut out,
            &crate::desktop::markdown::value::to_rich_text(doc),
        );
    } else {
        crate::desktop::html::writer::push_fragment_escaped(&mut out, source);
    }
    out
}

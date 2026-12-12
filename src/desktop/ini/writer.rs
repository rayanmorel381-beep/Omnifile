//! INI writer helpers for serializing sections and key/value pairs.

/// Serializes INI sections and key/value entries into text.
pub fn write_ini(sections: &[(&str, Vec<(&str, &str)>)]) -> String {
    let mut out = String::new();
    for (i, (section, entries)) in sections.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        if !section.is_empty() {
            out.push('[');
            out.push_str(section);
            out.push_str("]\n");
        }
        for (key, value) in entries {
            out.push_str(key);
            out.push_str(" = ");
            out.push_str(value);
            out.push('\n');
        }
    }
    out
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::renderer::compact_string;
use crate::core::omni::renderer::sorted_entries;
use crate::core::omni::value::OmniValue;

pub(crate) fn write_ini_omni(value: &OmniValue) -> Result<String, ConvertError> {
    let (global_kv, sections) = match value {
        OmniValue::Map(entries) => {
            let mut globals = Vec::new();
            let mut sections = Vec::new();
            for (key, entry) in sorted_entries(entries) {
                match entry {
                    OmniValue::Map(children) => {
                        let section_entries = sorted_entries(children)
                            .into_iter()
                            .map(|(child_key, child_value)| {
                                (child_key.clone(), compact_string(child_value))
                            })
                            .collect();
                        sections.push((key.clone(), section_entries));
                    }
                    _ => globals.push((key.clone(), compact_string(entry))),
                }
            }
            (globals, sections)
        }
        OmniValue::Table { headers, rows } => {
            let sections = rows
                .iter()
                .enumerate()
                .map(|(index, row)| {
                    let name = row
                        .first()
                        .map(compact_string)
                        .filter(|text| !text.is_empty())
                        .unwrap_or_else(|| index.to_string());
                    let entries = headers
                        .iter()
                        .zip(row.iter())
                        .skip(1)
                        .map(|(header, entry)| (header.clone(), compact_string(entry)))
                        .collect();
                    (name, entries)
                })
                .collect();
            (Vec::new(), sections)
        }
        OmniValue::Array(items) => {
            let sections = items
                .iter()
                .enumerate()
                .map(|(index, item)| match item {
                    OmniValue::Map(entries) => {
                        let name = entries
                            .first()
                            .map(|(_, entry)| compact_string(entry))
                            .filter(|text| !text.is_empty())
                            .unwrap_or_else(|| index.to_string());
                        let values = entries
                            .iter()
                            .skip(1)
                            .map(|(key, entry)| (key.clone(), compact_string(entry)))
                            .collect();
                        (name, values)
                    }
                    _ => (
                        index.to_string(),
                        vec![("value".to_owned(), compact_string(item))],
                    ),
                })
                .collect();
            (Vec::new(), sections)
        }
        _ => {
            return Err(ConvertError::structure(
                "INI requires a Map, Table, or Array",
            ));
        }
    };

    let mut all_sections: Vec<(&str, Vec<(&str, &str)>)> = Vec::new();
    if !global_kv.is_empty() {
        all_sections.push((
            "",
            global_kv
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str()))
                .collect(),
        ));
    }
    for (name, entries) in &sections {
        all_sections.push((
            name.as_str(),
            entries
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str()))
                .collect(),
        ));
    }

    let out = crate::desktop::ini::writer::write_ini(&all_sections);
    crate::desktop::ini::validate_ini(out.as_bytes())
        .map_err(|e| ConvertError::parse(format!("{:?}", e.kind)))?;
    Ok(out)
}

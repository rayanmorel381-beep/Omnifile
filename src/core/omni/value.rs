//! Shared intermediate value representation used across all formats.

/// Unified in-memory representation used as the conversion bridge between
/// all supported formats.
///
/// Every parser eventually maps its native value model into `OmniValue`, which
/// allows the core facade to offer a uniform conversion and rendering API even
/// when the source and target formats have very different native structures.
#[derive(Debug, Clone, PartialEq)]
pub enum OmniValue {
    /// Absence of a value or explicit null marker.
    Null,
    /// Boolean scalar.
    Bool(bool),
    /// Signed integer scalar.
    Integer(i64),
    /// Floating-point scalar.
    Float(f64),
    /// Owned UTF-8 text.
    String(String),
    /// Ordered collection of nested values.
    Array(Vec<OmniValue>),
    /// Key/value object-like structure.
    Map(Vec<(String, OmniValue)>),
    /// Tabular structure used mainly for CSV-like data.
    Table {
        /// Column names for the table.
        headers: Vec<String>,
        /// Row payload, where each cell is itself an `OmniValue`.
        rows: Vec<Vec<OmniValue>>,
    },
}

/// Conversion from a format-native value into the common Omni representation.
///
/// Format modules implement this boundary for their own document/value types;
/// they never need to know about another format's internal representation.
pub(crate) trait IntoOmniValue {
    fn into_omni_value(self) -> Result<OmniValue, super::errors::ConvertError>;
}

/// Conversion from the common Omni representation into a format-native value.
///
/// Writers consume this boundary before serializing bytes in their native
/// format. Keeping the trait here makes the direction of the data flow
/// explicit and prevents format-to-format coupling.
pub(crate) trait FromOmniValue: Sized {
    fn from_omni_value(value: &OmniValue) -> Result<Self, super::errors::ConvertError>;
}

impl IntoOmniValue for OmniValue {
    fn into_omni_value(self) -> Result<OmniValue, super::errors::ConvertError> {
        Ok(self)
    }
}

impl FromOmniValue for OmniValue {
    fn from_omni_value(value: &OmniValue) -> Result<Self, super::errors::ConvertError> {
        Ok(value.clone())
    }
}

impl OmniValue {
    /// Returns the contained string slice when the value is `String`.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            OmniValue::String(s) => Some(s),
            _ => None,
        }
    }

    /// Returns the contained boolean when the value is `Bool`.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            OmniValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// Returns the contained integer when the value is `Integer`.
    pub fn as_integer(&self) -> Option<i64> {
        match self {
            OmniValue::Integer(n) => Some(*n),
            _ => None,
        }
    }

    /// Returns the contained floating-point number when the value is `Float`.
    pub fn as_float(&self) -> Option<f64> {
        match self {
            OmniValue::Float(f) => Some(*f),
            _ => None,
        }
    }

    /// Borrows the contained array items when the value is `Array`.
    pub fn as_array(&self) -> Option<&[OmniValue]> {
        match self {
            OmniValue::Array(v) => Some(v),
            _ => None,
        }
    }

    /// Borrows the contained key/value entries when the value is `Map`.
    pub fn as_map(&self) -> Option<&[(String, OmniValue)]> {
        match self {
            OmniValue::Map(m) => Some(m),
            _ => None,
        }
    }

    /// Borrows the `(headers, rows)` pair when the value is `Table`.
    pub fn as_table(&self) -> Option<(&[String], &[Vec<OmniValue>])> {
        match self {
            OmniValue::Table { headers, rows } => Some((headers, rows)),
            _ => None,
        }
    }

    /// Returns `true` when the value is the `Null` variant.
    pub fn is_null(&self) -> bool {
        matches!(self, OmniValue::Null)
    }

    /// Returns a stable, human-readable kind name for the current variant.
    pub fn type_name(&self) -> &'static str {
        match self {
            OmniValue::Null => "null",
            OmniValue::Bool(_) => "bool",
            OmniValue::Integer(_) => "integer",
            OmniValue::Float(_) => "float",
            OmniValue::String(_) => "string",
            OmniValue::Array(_) => "array",
            OmniValue::Map(_) => "map",
            OmniValue::Table { .. } => "table",
        }
    }
}

pub(super) fn field<'a>(value: &'a OmniValue, name: &str) -> Option<&'a OmniValue> {
    value
        .as_map()?
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, v)| v)
}

pub(super) fn workbook_to_table(
    value: &OmniValue,
) -> Result<OmniValue, super::errors::ConvertError> {
    use super::{errors::ConvertError, renderer::compact_string};
    let [sheet] = field(value, "sheets")
        .and_then(OmniValue::as_array)
        .unwrap_or_default()
    else {
        return Err(ConvertError::structure(
            "tabular export requires exactly one sheet",
        ));
    };
    let rows = field(sheet, "rows")
        .and_then(OmniValue::as_array)
        .unwrap_or_default();
    let width = rows
        .iter()
        .filter_map(OmniValue::as_array)
        .map(<[OmniValue]>::len)
        .max()
        .unwrap_or(0);
    if width == 0 {
        return Err(ConvertError::structure(
            "tabular export requires at least one column",
        ));
    }
    if width
        .checked_mul(rows.len())
        .is_none_or(|cells| cells > 250_000)
    {
        return Err(ConvertError::structure(
            "tabular export exceeds the 250,000-cell limit",
        ));
    }
    let one_cell = |row: &[OmniValue], i| {
        let v = row.get(i).unwrap_or(&OmniValue::Null);
        field(v, "value")
            .filter(|cached| !matches!(cached, OmniValue::Null))
            .or_else(|| field(v, "formula"))
            .unwrap_or(v)
            .clone()
    };
    let mut names = std::collections::BTreeSet::new();
    let headers = rows[0].as_array().unwrap_or_default();
    let headers = (0..width)
        .map(|i| {
            let cell = one_cell(headers, i);
            let mut name = if matches!(cell, OmniValue::Null) {
                String::new()
            } else {
                compact_string(&cell)
            };
            if name.is_empty() || names.contains(&name) {
                name = format!("column_{}", i + 1);
                while names.contains(&name) {
                    name.push('_');
                }
            }
            names.insert(name.clone());
            name
        })
        .collect();
    let rows = rows[1..]
        .iter()
        .map(|row| {
            let row = row.as_array().unwrap_or_default();
            (0..width)
                .map(|i| {
                    let v = one_cell(row, i);
                    if matches!(v, OmniValue::Null) {
                        OmniValue::String(String::new())
                    } else {
                        v
                    }
                })
                .collect()
        })
        .collect();
    Ok(OmniValue::Table { headers, rows })
}

#[derive(Debug, Clone, PartialEq)]
pub enum OmniValue {
    Null,
    Bool(bool),
    Integer(i64),
    Float(f64),
    String(String),
    Array(Vec<OmniValue>),
    Map(Vec<(String, OmniValue)>),
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<OmniValue>>,
    },
}

impl OmniValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            OmniValue::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            OmniValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_integer(&self) -> Option<i64> {
        match self {
            OmniValue::Integer(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_float(&self) -> Option<f64> {
        match self {
            OmniValue::Float(f) => Some(*f),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[OmniValue]> {
        match self {
            OmniValue::Array(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_map(&self) -> Option<&[(String, OmniValue)]> {
        match self {
            OmniValue::Map(m) => Some(m),
            _ => None,
        }
    }

    pub fn as_table(&self) -> Option<(&[String], &[Vec<OmniValue>])> {
        match self {
            OmniValue::Table { headers, rows } => Some((headers, rows)),
            _ => None,
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, OmniValue::Null)
    }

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

pub(crate) fn field<'a>(value: &'a OmniValue, name: &str) -> Option<&'a OmniValue> {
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

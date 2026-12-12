use super::compile::matches_pattern;
use crate::desktop::json::document::Value;
use std::cmp::Ordering;

pub(super) fn validate(schema: &Value, value: &Value) -> Result<(), String> {
    if let Value::Bool(allowed) = schema {
        return if *allowed {
            Ok(())
        } else {
            Err("value forbidden".into())
        };
    }
    if let Some(expected) = schema.get("type") {
        let matches = match expected.as_array() {
            Some(types) => types
                .iter()
                .any(|t| accepts_type(value, t.as_str().unwrap_or_default())),
            None => accepts_type(value, expected.as_str().unwrap_or_default()),
        };
        if !matches {
            return Err(format!("expected {expected}"));
        }
    }
    if schema.get("const").is_some_and(|x| x != value)
        || schema["enum"]
            .as_array()
            .is_some_and(|a| !a.contains(value))
    {
        return Err("value outside permitted choices".into());
    }
    if compare_numbers(value, &schema["minimum"]) == Some(Ordering::Less)
        || compare_numbers(value, &schema["maximum"]) == Some(Ordering::Greater)
        || matches!(
            compare_numbers(value, &schema["exclusiveMinimum"]),
            Some(Ordering::Less | Ordering::Equal)
        )
    {
        return Err("number outside bounds".into());
    }
    if let Some(text) = value.as_str() {
        if below(schema, "minLength", text.chars().count())
            || schema["pattern"]
                .as_str()
                .is_some_and(|p| !matches_pattern(p, text))
        {
            return Err("string constraint failed".into());
        }
    }
    if let Some(items) = value.as_array() {
        if below(schema, "minItems", items.len())
            || schema["maxItems"]
                .as_u64()
                .is_some_and(|max| items.len() as u64 > max)
        {
            return Err("array length constraint failed".into());
        }
        for (i, item) in items.iter().enumerate() {
            if let Some(rule) = schema.get("items") {
                validate(rule, item).map_err(|error| format!("[{i}]: {error}"))?;
            }
            if schema["uniqueItems"] == true && items[..i].contains(item) {
                return Err(format!("[{i}]: duplicate item"));
            }
        }
    }
    if let Some(fields) = value.as_object() {
        if below(schema, "minProperties", fields.len()) {
            return Err("too few properties".into());
        }
        for key in schema["required"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if !fields.contains_key(key) {
                return Err(format!("missing property {key}"));
            }
        }
        for (key, entry) in fields {
            if let Some(rule) = schema["properties"]
                .get(key)
                .or_else(|| schema.get("additionalProperties"))
            {
                validate(rule, entry).map_err(|error| format!("{key}: {error}"))?;
            }
        }
    }
    alternatives(schema, value)?;
    if let (Some(condition), Some(rule)) = (schema.get("if"), schema.get("then")) {
        if validate(condition, value).is_ok() {
            validate(rule, value)?;
        }
    }
    Ok(())
}

fn below(schema: &Value, key: &str, size: usize) -> bool {
    schema[key].as_u64().is_some_and(|min| (size as u64) < min)
}

fn alternatives(schema: &Value, value: &Value) -> Result<(), String> {
    for keyword in ["allOf", "anyOf", "oneOf"] {
        let Some(options) = schema[keyword].as_array() else {
            continue;
        };
        let mut matches = options.iter().filter(|rule| validate(rule, value).is_ok());
        let valid = match keyword {
            "allOf" => matches.count() == options.len(),
            "anyOf" => matches.next().is_some(),
            _ => matches.next().is_some() && matches.next().is_none(),
        };
        if !valid {
            return Err(format!("{keyword} constraint failed"));
        }
    }
    Ok(())
}

fn accepts_type(value: &Value, kind: &str) -> bool {
    match kind {
        "null" => value.is_null(),
        "boolean" => matches!(value, Value::Bool(_)),
        "number" => matches!(value, Value::Number(_)),
        "integer" => value
            .as_f64()
            .is_some_and(|n| n.is_finite() && n.fract() == 0.0),
        "string" => value.is_string(),
        "array" => value.is_array(),
        "object" => value.as_object().is_some(),
        _ => false,
    }
}

fn compare_numbers(a: &Value, b: &Value) -> Option<Ordering> {
    match (a, b) {
        (Value::Number(a_text), Value::Number(b_text)) => {
            if let (Ok(a), Ok(b)) = (a_text.parse::<i128>(), b_text.parse::<i128>()) {
                return Some(a.cmp(&b));
            }
            a.as_f64()?.partial_cmp(&b.as_f64()?)
        }
        _ => None,
    }
}

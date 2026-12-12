use crate::desktop::json::document::Value;

enum Pattern {
    HexDigest,
    CsvPath,
}

impl Pattern {
    fn parse(source: &str) -> Option<Self> {
        match source {
            "^[a-f0-9]{64}$" => Some(Self::HexDigest),
            r"^[A-Za-z0-9_-]+(?:/[A-Za-z0-9_-]+)*/[A-Za-z0-9_-]+\.csv$" => Some(Self::CsvPath),
            _ => None,
        }
    }

    fn accepts(self, text: &str) -> bool {
        match self {
            Self::HexDigest => {
                text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            }
            Self::CsvPath => text.strip_suffix(".csv").is_some_and(|path| {
                let mut parts = path.split('/');
                parts.clone().nth(1).is_some()
                    && parts.all(|segment| {
                        !segment.is_empty()
                            && segment
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
                    })
            }),
        }
    }
}

pub(super) fn matches_pattern(pattern: &str, value: &str) -> bool {
    Pattern::parse(pattern).is_some_and(|p| p.accepts(value))
}

fn known_type(name: &str) -> bool {
    matches!(
        name,
        "null" | "boolean" | "number" | "integer" | "string" | "array" | "object"
    )
}

pub(super) fn check(schema: &Value, depth: usize) -> Result<(), String> {
    if depth > 64 {
        return Err("schema nesting limit exceeded".into());
    }
    if matches!(schema, Value::Bool(_)) {
        return Ok(());
    }
    for (name, value) in schema
        .as_object()
        .ok_or("schema must be an object or boolean")?
    {
        let valid = match name.as_str() {
            "properties" => {
                for nested in value
                    .as_object()
                    .ok_or("properties must be an object")?
                    .values()
                {
                    check(nested, depth + 1)?;
                }
                true
            }
            "additionalProperties" | "items" | "if" | "then" => {
                check(value, depth + 1)?;
                true
            }
            "allOf" | "oneOf" | "anyOf" => {
                let alternatives = value.as_array().ok_or("alternatives must be an array")?;
                for nested in alternatives {
                    check(nested, depth + 1)?;
                }
                !alternatives.is_empty()
            }
            "pattern" => value.as_str().and_then(Pattern::parse).is_some(),
            "type" => {
                value.as_str().is_some_and(known_type)
                    || value.as_array().is_some_and(|types| {
                        !types.is_empty()
                            && types.iter().all(|t| t.as_str().is_some_and(known_type))
                    })
            }
            "minimum" | "maximum" | "exclusiveMinimum" => {
                value.as_f64().is_some_and(f64::is_finite)
            }
            "minLength" | "minItems" | "maxItems" | "minProperties" => value.as_u64().is_some(),
            "required" => value
                .as_array()
                .is_some_and(|v| v.iter().all(Value::is_string)),
            "enum" => value.as_array().is_some_and(|v| !v.is_empty()),
            "uniqueItems" => matches!(value, Value::Bool(_)),
            "$schema" | "title" => value.is_string(),
            "const" => true,
            _ => return Err(format!("unsupported schema keyword: {name}")),
        };
        if !valid {
            return Err(format!(
                "invalid or unsupported schema keyword value: {name}"
            ));
        }
    }
    Ok(())
}

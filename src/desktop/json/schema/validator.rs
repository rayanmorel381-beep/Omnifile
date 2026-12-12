use super::{compile, constraints};
use crate::desktop::json::document::Value;

pub struct Validator {
    root: Value,
}

pub fn validator_for(schema: &Value) -> Result<Validator, String> {
    compile::check(schema, 0)?;
    Ok(Validator {
        root: schema.clone(),
    })
}

impl Validator {
    pub fn validate(&self, value: &Value) -> Result<(), String> {
        constraints::validate(&self.root, value)
            .map_err(|error| format!("schema validation: {error}"))
    }
}

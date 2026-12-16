mod lexer;
mod scalar;
pub mod value;

pub mod parser;
pub mod writer;

pub use crate::core::omni::errors::YamlErrorKind;
pub use parser::{parse_yaml, validate_yaml};
pub use value::YamlValue;

pub use crate::core::omni::errors::{YamlError, YamlErrorPosition};
pub use parser::{DEFAULT_YAML_LIMITS, YamlLimits, YamlParser};
pub use parser::{parse_yaml_with_limits, parse_yaml_with_max_depth};
pub mod document {
    pub use crate::core::omni::parser::parse_yaml_document as parse;
}
pub use writer::{push_yaml_value, write_yaml_document, write_yaml_map};

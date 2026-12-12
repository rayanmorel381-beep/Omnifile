//! YAML support for Omnifile.
//!
//! YAML is flexible but easy to parse unsafely if limits and indentation rules
//! are not handled carefully. This module provides a constrained, dependency-free
//! implementation that focuses on mappings, sequences, scalars, and strict
//! structural validation.
//!
//! ## Responsibilities
//!
//! - line-based scanning with indentation tracking
//! - scalar classification for nulls, booleans, strings, and numbers
//! - configurable limits for depth, scalar length, mappings, and sequences
//! - conversion into the shared `OmniValue` representation
//! - deterministic YAML serialization
//!
//! ## Internal structure
//!
//! - `parser` coordinates the high-level document parse
//! - `lexer` yields significant YAML lines and indentation info
//! - `scalar` resolves plain or quoted scalar values
//! - `value` defines the native `YamlValue` view
//! - `writer` serializes YAML output
//! - `error` reports format-specific failures

pub mod error;
mod lexer;
mod scalar;
pub mod value;

pub mod parser;
pub mod writer;

pub use error::YamlErrorKind;
pub use parser::{parse_yaml, validate_yaml};
pub use value::YamlValue;

pub use error::{YamlError, YamlErrorPosition};
pub use parser::{DEFAULT_YAML_LIMITS, YamlLimits, YamlParser};
pub use parser::{parse_yaml_with_limits, parse_yaml_with_max_depth};
/// Compatibility entry point; the YAML-to-JSON value adapter lives in Omni.
pub mod document {
    pub use crate::core::omni::parser::parse_yaml_document as parse;
}
pub use writer::{push_yaml_value, write_yaml_document, write_yaml_map};

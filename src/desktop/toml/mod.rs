//! TOML support for Omnifile.
//!
//! This module handles TOML documents as structured configuration data. It
//! includes a parser, serializer, native value model, and format-specific error
//! reporting designed to work cleanly with the shared `OmniValue` bridge.
//!
//! ## Main responsibilities
//!
//! - parse tables, arrays, strings, booleans, and numbers
//! - enforce configurable resource limits
//! - report line-aware errors for invalid keys, strings, or nesting
//! - serialize normalized TOML output deterministically
//!
//! ## Reading order for maintainers
//!
//! Start with `parser`, then look at `lexer`, `value`, and finally `writer`.
//! That mirrors the actual data flow used by the rest of the crate.

pub mod error;
mod lexer;
pub mod value;

pub mod parser;
pub mod writer;

pub use error::TomlErrorKind;
pub use parser::{parse_toml, validate_toml};
pub use value::TomlValue;

pub use error::{TomlError, TomlErrorPosition};
pub use parser::{DEFAULT_TOML_LIMITS, TomlLimits, TomlParser};
pub use parser::{parse_toml_with_limits, parse_toml_with_max_depth};

pub use writer::{
    push_toml_array_section, push_toml_escaped, push_toml_num, push_toml_section, push_toml_str,
};

//! JSON support for Omnifile.
//!
//! This module contains the crate's JSON parser, validator, native JSON value
//! type, and serializer. It is one of the main reference implementations in the
//! workspace because JSON maps cleanly to the shared `OmniValue` model and is
//! used heavily in tests and examples.
//!
//! ## What to expect here
//!
//! - a recursive but limit-aware JSON parser
//! - helper logic for numeric literals and escaped strings
//! - duplicate-key handling policies for stricter validation workflows
//! - stable JSON output generation through the writer layer
//!
//! ## Submodules
//!
//! - `parser` contains `JsonParser`, limits, and validation helpers
//! - `lexer` is the low-level byte cursor
//! - `number` parses JSON numbers
//! - `string` validates escapes and UTF-8 in JSON strings
//! - `value` defines the native `JsonValue` representation
//! - `writer` serializes JSON back into canonical text
//! - `error` provides JSON-specific diagnostics
//!
//! If you are learning how Omnifile works internally, this is a good format to
//! study first because the JSON flow is both representative and well-covered by tests.

pub mod error;
mod lexer;
mod number;
mod pretty;
mod string;
pub mod value;

pub mod parser;
pub mod writer;

pub use error::JsonErrorKind;
pub use parser::{
    DEFAULT_JSON_LIMITS, DEFAULT_JSON_MAX_DEPTH, DuplicateKeyPolicy, JsonLimits, parse_json,
    validate_json,
};
pub use pretty::pretty_json;
pub use value::JsonValue;

pub use error::{JsonError, JsonErrorPosition};
pub use parser::{DEFAULT_LIMITS, JsonParser};
pub use parser::{parse_json_with_limits, parse_json_with_max_depth};
pub const DEFAULT_MAX_DEPTH: usize = DEFAULT_JSON_MAX_DEPTH;
pub mod document;
pub mod schema;
pub use writer::{
    JsonVal, push_json_escaped, write_json_array, write_json_object, write_json_object_pretty,
};

pub(crate) use string::decode_quoted_json;

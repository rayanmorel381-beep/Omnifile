mod pretty;
pub mod value;

pub mod parser;
pub(crate) use parser::string::decode_quoted_json;
pub(crate) use parser::{lexer, number, string};
pub mod writer;

pub use crate::core::omni::errors::JsonErrorKind;
pub use parser::{
    DEFAULT_JSON_LIMITS, DEFAULT_JSON_MAX_DEPTH, DuplicateKeyPolicy, JsonLimits, parse_json,
    validate_json,
};
pub use pretty::pretty_json;
pub use value::JsonValue;

pub use crate::core::omni::errors::{JsonError, JsonErrorPosition};
pub use parser::DEFAULT_MAX_DEPTH;
pub use parser::{DEFAULT_LIMITS, JsonParser};
pub use parser::{parse_json_with_limits, parse_json_with_max_depth};
pub mod document;
pub mod schema;
pub use writer::{
    JsonVal, push_json_escaped, write_json_array, write_json_object, write_json_object_pretty,
    write_jsonl,
};

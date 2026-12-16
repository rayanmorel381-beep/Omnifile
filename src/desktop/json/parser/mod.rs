mod engine;
mod error;

pub(crate) use engine::{lexer, number, string};
pub const DEFAULT_MAX_DEPTH: usize = DEFAULT_JSON_MAX_DEPTH;

pub use engine::{
    DEFAULT_JSON_LIMITS, DEFAULT_JSON_MAX_DEPTH, DEFAULT_LIMITS, DuplicateKeyPolicy, JsonLimits,
    JsonParser, parse_json, parse_json_with_limits, parse_json_with_max_depth, parse_jsonl,
    validate_json, validate_jsonl,
};
pub(crate) use engine::{
    describe_omni, parse_json_omni, strict_validate_json, validate_json_file, validate_json_omni,
};

//! CSV support for Omnifile.
//!
//! This module implements the crate's lightweight CSV reader, validator, native
//! CSV value model, and serializer. It is intentionally focused on predictable,
//! dependency-free tabular processing rather than on every dialect variation in
//! the broader CSV ecosystem.
//!
//! ## What this module is good at
//!
//! - reading header-based tabular data
//! - validating row/column consistency
//! - converting tables into the shared `OmniValue::Table` representation
//! - serializing normalized table output back to CSV
//!
//! ## Internal structure
//!
//! - `parser` contains the main `CsvParser`, limits, and validation entry points
//! - `lexer` provides the low-level byte cursor used while scanning records
//! - `value` defines the native `CsvValue` view of parsed content
//! - `writer` serializes table data back into textual CSV
//! - `error` holds CSV-specific diagnostics
//!
//! For application code, prefer going through `omnifile::api` unless you need
//! direct access to `CsvValue` or CSV-specific limits.

pub mod error;
mod lexer;
pub mod value;

pub mod parser;
pub mod writer;

pub use error::CsvErrorKind;
pub use parser::{parse_csv, validate_csv};
pub use value::CsvValue;

pub use error::{CsvError, CsvErrorPosition};
pub use parser::parse_csv_with_limits;
pub use parser::{CsvLimits, CsvParser, DEFAULT_CSV_LIMITS};
pub use writer::{push_csv_field, write_csv};

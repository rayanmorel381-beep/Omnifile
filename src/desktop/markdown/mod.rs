//! Markdown support for Omnifile.
//!
//! Unlike the strictly data-oriented formats, Markdown sits halfway between
//! structured content and presentation. This module therefore focuses on the
//! subset of Markdown that is useful for parsing headings, paragraphs, lists,
//! code blocks, tables, quotes, inline spans, and lightweight metadata.
//!
//! ## Key pieces
//!
//! - `parser` handles block-level structures such as headings and lists
//! - `inline` parses emphasis, code spans, links, images, and inline math
//! - `lexer` walks the document line by line
//! - `value` defines the `MdNode` tree and metadata helpers
//! - `writer` turns the parsed tree back into Markdown text
//! - `error` reports Markdown-specific failures
//!
//! Markdown conversions are sometimes inherently lossy because the source format
//! mixes structure and presentation. The surrounding `omnifile::api` facade surfaces those
//! trade-offs through analysis warnings.

pub mod error;
mod inline;
mod lexer;
pub mod value;

pub mod parser;
pub mod writer;

pub use error::MdErrorKind;
pub use inline::MdInline;
pub use inline::validate_inline;
pub use parser::{parse_md, parse_md_with_limits, parse_md_with_max_depth, validate_md};
pub use value::{MdMeta, MdNode};

pub use error::{MdError, MdErrorPosition};
pub use parser::{DEFAULT_MD_LIMITS, MdLimits, MdParser};

pub use writer::{write_md_code_block, write_md_heading, write_md_row, write_md_table};

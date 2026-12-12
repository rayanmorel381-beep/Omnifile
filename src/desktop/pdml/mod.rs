//! PDML (Packet Details Markup Language) support for Omnifile.
//!
//! This module parses the XML export format produced by packet analyzers
//! (Wireshark `tshark -T pdml`) into a structured [`PdmlDocument`] of
//! packets, protos and fields. It is aimed at the first segmentation of
//! captured traffic into frames before any protocol-level analysis.
//!
//! ## Core goals
//!
//! - parse a PDML document into a browsable tree of packets and fields
//! - expose stable `name` / `show` / `value` attributes on every field
//! - decode raw bytes from the hex `value` attribute
//! - validate structure and tags, with configurable resource limits
//!
//! ## Submodules
//!
//! - `parser` performs the document-level parse
//! - `value` stores the native PDML node view
//! - `error` defines PDML-specific diagnostics

pub mod error;
pub mod parser;
pub mod value;

pub use error::PdmlErrorKind;
pub use parser::{parse_pdml, validate_pdml};
pub use value::PdmlDocument;

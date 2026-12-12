//! Omnifile is a zero-dependency multi-format parsing and conversion crate.
//!
//! Most users should start with [`api`], the public facade that exposes a
//! consistent API across CSV, HTML, INI, JSON, Markdown, PDF, PDML, TOML, XML,
//! and YAML.
//!
//! # Typical workflow
//!
//! 1. choose a [`api::Format`]
//! 2. [`api::parse`] or [`api::validate`] the input
//! 3. optionally inspect the shared [`api::OmniValue`]
//! 4. [`api::render`] or [`api::convert`] it into the target format
//!
//! ```rust
//! use omnifile::api::{convert_str, parse, validate, Format};
//!
//! let input = r#"{"name":"omnifile","ok":true}"#;
//! let value = parse(Format::Json, input)?;
//! validate(Format::Json, input)?;
//! let yaml = convert_str(input, Format::Json, Format::Yaml)?;
//!
//! assert!(yaml.contains("name: omnifile"));
//! # let _ = value;
//! # Ok::<(), omnifile::api::ConvertError>(())
//! ```
//!
//! # Crate organization
//!
//! - [`api`] — public facade for the private conversion engine
//! - `desktop`, `cao`, `mesh`, `media` — format modules grouped by family
//! - `tests/` — integration tests that double as executable examples

/// Public facade exposing the crate's format-neutral API.
pub mod api;
pub(crate) mod core;

pub mod cao;
pub mod desktop;
pub mod media;
pub mod mesh;

pub(crate) mod text;

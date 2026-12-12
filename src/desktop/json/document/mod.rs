//! Owned JSON documents with exact number spelling and source-member access.
//!
//! Use the borrowed parser for a quick validation pass and this layer when a
//! value must outlive the input or retain the decimal spelling of a number.
mod codec;
mod collections;
mod read;
mod write;

pub(crate) mod value;
pub use codec::{Decode, Encode};
pub use read::{from_reader, from_slice, from_slice_with_limits, from_str, raw_member};
pub use value::Value;
pub use write::{to_vec, to_vec_pretty};

pub type Error = std::io::Error;

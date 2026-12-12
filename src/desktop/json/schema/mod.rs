//! Validation of the audited SciForge JSON Schema subset.
//! Unsupported keywords are rejected rather than silently ignored.

//! Validation of the bounded JSON Schema subset used by SciForge profiles.
mod compile;
mod constraints;

mod validator;

pub use validator::{Validator, validator_for};

//! Shared, format-neutral infrastructure powering the `omnifile::api` facade.
//!
//! This folder groups the `omni*` building blocks of the crate:
//!
//! - `value` — shared intermediate value representation
//! - `errors` — unified, format-neutral error model
//! - `parser` — parse / validate / analyze / convert routing
//! - `writer` — format-neutral output sinks
//! - `renderer` — rendering and inspection helpers for `OmniValue`
//!
//! These modules are crate-internal. Downstream code should depend on the
//! curated public API re-exported from `omnifile::api`.

pub(crate) mod codec;
pub(crate) mod errors;
mod format;
#[cfg(feature = "pdf")]
pub(crate) mod ocr;
pub(crate) mod parser;
pub(crate) mod reader;
pub(crate) mod renderer;
pub(crate) mod value;
pub(crate) mod writer;

#[cfg(any(
    feature = "flac",
    feature = "jpeg",
    feature = "pdf",
    feature = "png",
    feature = "webp",
    feature = "zip"
))]
pub(crate) mod compression;
#[cfg(any(
    feature = "brep",
    feature = "dxf",
    feature = "iges",
    feature = "parasolid",
    feature = "step",
    feature = "fbx",
    feature = "glb",
    feature = "gltf",
    feature = "obj",
    feature = "ply",
    feature = "stl",
    feature = "three_mf"
))]
pub(crate) mod geometry;

#[cfg(any(feature = "pdf", feature = "zip", feature = "png"))]
pub(crate) mod checksum;
#[cfg(any(feature = "png", feature = "jpeg", feature = "webp"))]
pub(crate) mod raster;

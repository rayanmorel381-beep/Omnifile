#[cfg(omni_code)]
pub(crate) mod ast;
pub(crate) mod codec;
pub(crate) mod converter;
pub(crate) mod errors;
mod format;
#[cfg(omni_code)]
pub(crate) mod lexer;
#[cfg(feature = "pdf")]
pub(crate) mod ocr;
pub(crate) mod parser;
pub(crate) mod reader;
pub(crate) mod renderer;
#[cfg(omni_code)]
pub(crate) mod symbols;
pub(crate) mod value;
pub(crate) mod writer;

#[cfg(any(
    feature = "flac",
    feature = "jpeg",
    feature = "pdf",
    feature = "png",
    feature = "webp",
    feature = "zip",
    feature = "tiff"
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

#[cfg(any(
    feature = "pdf",
    feature = "zip",
    feature = "png",
    feature = "ogg",
    feature = "tiff"
))]
pub(crate) mod checksum;
#[cfg(any(feature = "png", feature = "jpeg", feature = "webp", feature = "tiff"))]
pub(crate) mod raster;
#[cfg(omni_code)]
pub(crate) mod sitter;

use super::model::{document::Analysis, source::SourceFile};
use crate::{code, core::omni::format::Format};
use tree_sitter::{Language, Node};

pub(super) type Analyze = fn(&SourceFile, Node<'_>) -> Analysis;

pub(super) fn for_format(format: Format) -> Option<(Language, Analyze)> {
    let (language, analyze): (fn() -> Language, Analyze) = match format {
        #[cfg(feature = "c")]
        Format::C => (code::c::grammar::language, code::c::parser::analyze),
        #[cfg(feature = "cobol")]
        Format::Cobol => (code::cobol::grammar::language, code::cobol::parser::analyze),
        #[cfg(feature = "cpp")]
        Format::Cpp => (code::cpp::grammar::language, code::cpp::analysis::enrich),
        #[cfg(feature = "cuda")]
        Format::Cuda => (code::cuda::grammar::language, code::cuda::parser::analyze),
        #[cfg(feature = "java")]
        Format::Java => (code::java::grammar::language, code::java::analysis::enrich),
        #[cfg(feature = "javascript")]
        Format::JavaScript => (
            code::javascript::grammar::language,
            code::javascript::analysis::enrich,
        ),
        #[cfg(feature = "opencl")]
        Format::OpenCl => (
            code::opencl::grammar::language,
            code::opencl::parser::analyze,
        ),
        #[cfg(feature = "python")]
        Format::Python => (
            code::python::grammar::language,
            code::python::analysis::enrich,
        ),
        #[cfg(feature = "ruby")]
        Format::Ruby => (code::ruby::grammar::language, code::ruby::parser::analyze),
        #[cfg(feature = "rust")]
        Format::Rust => (code::rust::grammar::language, code::rust::analysis::enrich),
        #[cfg(feature = "sql")]
        Format::Sql => (code::sql::grammar::language, code::sql::parser::analyze),
        #[cfg(feature = "swift")]
        Format::Swift => (code::swift::grammar::language, code::swift::parser::analyze),
        #[cfg(feature = "tsql")]
        Format::Tsql => (code::tsql::grammar::language, code::tsql::parser::analyze),
        #[cfg(feature = "typescript")]
        Format::TypeScript => (
            code::typescript::grammar::language,
            code::typescript::parser::analyze,
        ),
        #[cfg(feature = "typescript")]
        Format::Tsx => (
            code::typescript::grammar::tsx,
            code::typescript::parser::analyze,
        ),
        _ => return None,
    };
    Some((language(), analyze))
}

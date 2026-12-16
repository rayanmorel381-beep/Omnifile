pub use crate::core::omni::converter::{
    convert, convert_file, convert_into_writer, convert_reader, convert_str,
};
#[cfg(feature = "pdf")]
pub use crate::core::omni::converter::{convert_pdf_with_ocr, convert_with_pdf_images};
pub use crate::core::omni::errors::{
    ConvertError, ConvertErrorKind, ErrorContext, ExchangeError, ExchangeResult,
};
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
pub use crate::core::omni::geometry::{
    Assembly, GeometryDocument, GeometryPart, Mesh, MeshTopology, Transform, Unit, Vertex,
};
#[cfg(feature = "pdf")]
pub use crate::core::omni::parser::conversion_image_references;
#[cfg(feature = "yaml")]
pub use crate::core::omni::parser::parse_yaml_document;
#[cfg(feature = "pdf")]
pub use crate::core::omni::parser::read_pdf_layout;
#[cfg(feature = "html")]
pub use crate::core::omni::parser::render_page;
pub use crate::core::omni::parser::{
    AnalysisReport, Format, analyze, analyze_bytes, analyze_file, describe, describe_bytes,
    describe_file, format_bytes, format_content, normalize, normalize_bytes, parse, parse_bytes,
    parse_file, parse_max_depth, parse_reader, render, serialize, strict_validate,
    strict_validate_bytes, strict_validate_file, validate, validate_bytes, validate_file,
    write_file, write_writer,
};
pub use crate::core::omni::renderer::{
    compact_string, is_container, is_empty, is_scalar, node_count, value_depth,
};
pub use crate::core::omni::value::OmniValue;
pub use crate::core::typed;
#[cfg(feature = "html")]
pub use crate::desktop::html::renderer::render_md_html;
#[cfg(feature = "pdf")]
pub use crate::desktop::pdf::writer::PdfImageAsset;
#[cfg(feature = "txt")]
pub use crate::desktop::txt::reader::read_txt_lines;

#[cfg(feature = "csv")]
pub use crate::desktop::csv::parser::{CsvLimits, DEFAULT_CSV_LIMITS};
#[cfg(feature = "csv")]
pub use crate::desktop::csv::{CsvErrorKind, CsvValue, parse_csv, validate_csv};
#[cfg(feature = "html")]
pub use crate::desktop::html::parser::{DEFAULT_HTML_LIMITS, HtmlLimits};
#[cfg(feature = "html")]
pub use crate::desktop::html::{HtmlErrorKind, HtmlValue, parse_html, validate_html};
#[cfg(feature = "ini")]
pub use crate::desktop::ini::parser::{DEFAULT_INI_LIMITS, IniLimits};
#[cfg(feature = "ini")]
pub use crate::desktop::ini::{IniErrorKind, IniValue, parse_ini, validate_ini};
#[cfg(feature = "json")]
pub use crate::desktop::json::{
    DEFAULT_JSON_LIMITS, DEFAULT_JSON_MAX_DEPTH, DuplicateKeyPolicy, JsonErrorKind, JsonLimits,
    JsonValue, parse_json, validate_json,
};
#[cfg(feature = "markdown")]
pub use crate::desktop::markdown::parser::{DEFAULT_MD_LIMITS, MdLimits};
#[cfg(feature = "markdown")]
pub use crate::desktop::markdown::{
    MdErrorKind, MdInline, MdMeta, MdNode, parse_md, validate_inline, validate_md,
};
#[cfg(feature = "pdf")]
pub use crate::desktop::pdf::parser::{DEFAULT_PDF_LIMITS, PdfLimits};
#[cfg(feature = "pdf")]
pub use crate::desktop::pdf::{PdfErrorKind, PdfValue, parse_pdf, validate_pdf};
#[cfg(feature = "pdml")]
pub use crate::desktop::pdml::parser::{DEFAULT_PDML_LIMITS, PdmlLimits};
#[cfg(feature = "pdml")]
pub use crate::desktop::pdml::{PdmlDocument, PdmlErrorKind, parse_pdml, validate_pdml};
#[cfg(feature = "toml")]
pub use crate::desktop::toml::parser::{DEFAULT_TOML_LIMITS, TomlLimits};
#[cfg(feature = "toml")]
pub use crate::desktop::toml::{TomlErrorKind, TomlValue, parse_toml, validate_toml};
#[cfg(feature = "xml")]
pub use crate::desktop::xml::parser::{DEFAULT_XML_LIMITS, XmlLimits};
#[cfg(feature = "xml")]
pub use crate::desktop::xml::{XmlErrorKind, XmlValue, parse_xml, validate_xml};
#[cfg(feature = "yaml")]
pub use crate::desktop::yaml::parser::{DEFAULT_YAML_LIMITS, YamlLimits};
#[cfg(feature = "yaml")]
pub use crate::desktop::yaml::{YamlErrorKind, YamlValue, parse_yaml, validate_yaml};

#[cfg(feature = "csv")]
impl CsvLimits {
    pub fn parse<'a>(
        self,
        input: &'a [u8],
    ) -> Result<CsvValue<'a>, crate::core::omni::errors::CsvError> {
        crate::desktop::csv::parser::CsvParser::new(input)
            .limits(self)
            .parse()
    }

    pub fn validate(self, input: &[u8]) -> Result<(), crate::core::omni::errors::CsvError> {
        crate::desktop::csv::parser::CsvParser::new(input)
            .limits(self)
            .validate()
    }
}

#[cfg(feature = "html")]
impl HtmlLimits {
    pub fn parse<'a>(
        self,
        input: &'a [u8],
    ) -> Result<HtmlValue<'a>, crate::core::omni::errors::HtmlError> {
        crate::desktop::html::parser::HtmlParser::new(input)
            .limits(self)
            .parse()
    }

    pub fn validate(self, input: &[u8]) -> Result<(), crate::core::omni::errors::HtmlError> {
        crate::desktop::html::parser::HtmlParser::new(input)
            .limits(self)
            .validate()
    }
}

#[cfg(feature = "ini")]
impl IniLimits {
    pub fn parse<'a>(
        self,
        input: &'a [u8],
    ) -> Result<Vec<IniValue<'a>>, crate::core::omni::errors::IniError> {
        crate::desktop::ini::parser::IniParser::new(input)
            .limits(self)
            .parse()
    }

    pub fn validate(self, input: &[u8]) -> Result<(), crate::core::omni::errors::IniError> {
        crate::desktop::ini::parser::IniParser::new(input)
            .limits(self)
            .validate()
    }
}

#[cfg(feature = "json")]
impl JsonLimits {
    pub fn parse<'a>(
        self,
        input: &'a [u8],
    ) -> Result<JsonValue<'a>, crate::core::omni::errors::JsonError> {
        crate::desktop::json::parser::JsonParser::new(input)
            .limits(self)
            .parse()
    }

    pub fn validate(self, input: &[u8]) -> Result<(), crate::core::omni::errors::JsonError> {
        crate::desktop::json::parser::JsonParser::new(input)
            .limits(self)
            .validate()
    }
}

#[cfg(feature = "markdown")]
impl MdLimits {
    pub fn parse(self, input: &[u8]) -> Result<MdNode, crate::core::omni::errors::MdError> {
        crate::desktop::markdown::parser::MdParser::new(input)
            .limits(self)
            .parse()
    }

    pub fn validate(self, input: &[u8]) -> Result<(), crate::core::omni::errors::MdError> {
        crate::desktop::markdown::parser::MdParser::new(input)
            .limits(self)
            .validate()
    }
}

#[cfg(feature = "pdf")]
impl PdfLimits {
    pub fn parse(self, input: &[u8]) -> Result<PdfValue, crate::core::omni::errors::PdfError> {
        crate::desktop::pdf::parser::PdfParser::new(input)
            .limits(self)
            .parse()
    }

    pub fn validate(self, input: &[u8]) -> Result<(), crate::core::omni::errors::PdfError> {
        crate::desktop::pdf::parser::PdfParser::new(input)
            .limits(self)
            .validate()
    }
}

#[cfg(feature = "toml")]
impl TomlLimits {
    pub fn parse<'a>(
        self,
        input: &'a [u8],
    ) -> Result<TomlValue<'a>, crate::core::omni::errors::TomlError> {
        crate::desktop::toml::parser::TomlParser::new(input)
            .limits(self)
            .parse()
    }

    pub fn validate(self, input: &[u8]) -> Result<(), crate::core::omni::errors::TomlError> {
        crate::desktop::toml::parser::TomlParser::new(input)
            .limits(self)
            .validate()
    }
}

#[cfg(feature = "xml")]
impl XmlLimits {
    pub fn parse<'a>(
        self,
        input: &'a [u8],
    ) -> Result<XmlValue<'a>, crate::core::omni::errors::XmlError> {
        crate::desktop::xml::parser::XmlParser::new(input)
            .limits(self)
            .parse()
    }

    pub fn validate(self, input: &[u8]) -> Result<(), crate::core::omni::errors::XmlError> {
        crate::desktop::xml::parser::XmlParser::new(input)
            .limits(self)
            .validate()
    }
}

#[cfg(feature = "yaml")]
impl YamlLimits {
    pub fn parse<'a>(
        self,
        input: &'a [u8],
    ) -> Result<YamlValue<'a>, crate::core::omni::errors::YamlError> {
        crate::desktop::yaml::parser::YamlParser::new(input)
            .limits(self)
            .parse()
    }

    pub fn validate(self, input: &[u8]) -> Result<(), crate::core::omni::errors::YamlError> {
        crate::desktop::yaml::parser::YamlParser::new(input)
            .limits(self)
            .validate()
    }
}

#[cfg(feature = "pdml")]
impl PdmlLimits {
    pub fn parse<'a>(
        self,
        input: &'a [u8],
    ) -> Result<PdmlDocument<'a>, crate::core::omni::errors::PdmlError> {
        crate::desktop::pdml::parser::PdmlParser::new(input)
            .limits(self)
            .parse()
    }

    pub fn validate(self, input: &[u8]) -> Result<(), crate::core::omni::errors::PdmlError> {
        crate::desktop::pdml::parser::PdmlParser::new(input)
            .limits(self)
            .validate()
    }
}

macro_rules! define_from_to_helpers {
    ($($name:ident : $from:ident => $to:ident),+ $(,)?) => {
        $(
            #[doc = concat!(
                "Convenience wrapper around [`convert`] for `",
                stringify!($from),
                " -> ",
                stringify!($to),
                "` conversions."
            )]
            pub fn $name(input: &[u8]) -> Result<Vec<u8>, ConvertError> {
                convert(Format::$from, Format::$to, input)
            }
        )+
    };
}

define_from_to_helpers!(
    from_csv_to_csv: Csv => Csv,
    from_csv_to_html: Csv => Html,
    from_csv_to_ini: Csv => Ini,
    from_csv_to_json: Csv => Json,
    from_csv_to_markdown: Csv => Markdown,
    from_csv_to_pdf: Csv => Pdf,
    from_csv_to_toml: Csv => Toml,
    from_csv_to_xml: Csv => Xml,
    from_csv_to_yaml: Csv => Yaml,
    from_html_to_csv: Html => Csv,
    from_html_to_html: Html => Html,
    from_html_to_ini: Html => Ini,
    from_html_to_json: Html => Json,
    from_html_to_markdown: Html => Markdown,
    from_html_to_pdf: Html => Pdf,
    from_html_to_toml: Html => Toml,
    from_html_to_xml: Html => Xml,
    from_html_to_yaml: Html => Yaml,
    from_ini_to_csv: Ini => Csv,
    from_ini_to_html: Ini => Html,
    from_ini_to_ini: Ini => Ini,
    from_ini_to_json: Ini => Json,
    from_ini_to_markdown: Ini => Markdown,
    from_ini_to_pdf: Ini => Pdf,
    from_ini_to_toml: Ini => Toml,
    from_ini_to_xml: Ini => Xml,
    from_ini_to_yaml: Ini => Yaml,
    from_json_to_csv: Json => Csv,
    from_json_to_html: Json => Html,
    from_json_to_ini: Json => Ini,
    from_json_to_json: Json => Json,
    from_json_to_markdown: Json => Markdown,
    from_json_to_pdf: Json => Pdf,
    from_json_to_toml: Json => Toml,
    from_json_to_xml: Json => Xml,
    from_json_to_yaml: Json => Yaml,
    from_markdown_to_csv: Markdown => Csv,
    from_markdown_to_html: Markdown => Html,
    from_markdown_to_ini: Markdown => Ini,
    from_markdown_to_json: Markdown => Json,
    from_markdown_to_markdown: Markdown => Markdown,
    from_markdown_to_pdf: Markdown => Pdf,
    from_markdown_to_toml: Markdown => Toml,
    from_markdown_to_xml: Markdown => Xml,
    from_markdown_to_yaml: Markdown => Yaml,
    from_pdf_to_csv: Pdf => Csv,
    from_pdf_to_html: Pdf => Html,
    from_pdf_to_ini: Pdf => Ini,
    from_pdf_to_json: Pdf => Json,
    from_pdf_to_markdown: Pdf => Markdown,
    from_pdf_to_pdf: Pdf => Pdf,
    from_pdf_to_toml: Pdf => Toml,
    from_pdf_to_xml: Pdf => Xml,
    from_pdf_to_yaml: Pdf => Yaml,
    from_toml_to_csv: Toml => Csv,
    from_toml_to_html: Toml => Html,
    from_toml_to_ini: Toml => Ini,
    from_toml_to_json: Toml => Json,
    from_toml_to_markdown: Toml => Markdown,
    from_toml_to_pdf: Toml => Pdf,
    from_toml_to_toml: Toml => Toml,
    from_toml_to_xml: Toml => Xml,
    from_toml_to_yaml: Toml => Yaml,
    from_xml_to_csv: Xml => Csv,
    from_xml_to_html: Xml => Html,
    from_xml_to_ini: Xml => Ini,
    from_xml_to_json: Xml => Json,
    from_xml_to_markdown: Xml => Markdown,
    from_xml_to_pdf: Xml => Pdf,
    from_xml_to_toml: Xml => Toml,
    from_xml_to_xml: Xml => Xml,
    from_xml_to_yaml: Xml => Yaml,
    from_yaml_to_csv: Yaml => Csv,
    from_yaml_to_html: Yaml => Html,
    from_yaml_to_ini: Yaml => Ini,
    from_yaml_to_json: Yaml => Json,
    from_yaml_to_markdown: Yaml => Markdown,
    from_yaml_to_pdf: Yaml => Pdf,
    from_yaml_to_toml: Yaml => Toml,
    from_yaml_to_xml: Yaml => Xml,
    from_yaml_to_yaml: Yaml => Yaml,
);

#[cfg(feature = "flac")]
pub use crate::media::flac::{FlacAudio, FlacStreamInfo, decode_flac, inspect_flac, write_flac};
#[cfg(feature = "wav")]
pub use crate::media::wave::{Wave, parse_wav, write_wav};

#[cfg(feature = "tsv")]
pub use crate::desktop::tsv::{parse_tsv, validate_tsv, write_tsv};

#[cfg(feature = "stl")]
pub use crate::mesh::stl::{StlTriangle, parse_stl, write_stl_ascii, write_stl_binary};

#[cfg(feature = "aiff")]
pub use crate::media::aiff::{Aiff, parse_aiff, write_aiff};

#[cfg(feature = "markdown")]
pub use crate::desktop::markdown::parser::{
    markdown_metadata, markdown_sections, markdown_text, validate_inline_markdown,
};

#[cfg(feature = "html")]
pub use crate::desktop::html::writer::render_html_comment;

#[cfg(feature = "xml")]
pub use crate::desktop::xml::writer::render_xml_special;

#[cfg(any(feature = "png", feature = "jpeg", feature = "webp", feature = "tiff"))]
pub use crate::core::omni::raster::{Raster, decode_image, encode_image};

#[cfg(omni_code)]
pub mod source {
    pub use crate::core::omni::{
        ast::AstNode,
        sitter::{
            model::{
                ast::{
                    AstExpression, AstFunction, AstModule, AstParameter, ExpressionKind, Type,
                    TypeKind,
                },
                document::Analysis,
                partition::{Boundary, BoundaryKind, SourceUnit},
                semantic::{Reference, ReferenceKind, SemanticSymbol, SymbolVisibility},
                source::{FileId, SourceFile, Span},
                token::{Token, TokenKind, TokenStream},
            },
            parser::analyze_source,
        },
        symbols::{Symbol, SymbolKind},
    };
    #[cfg(feature = "rust")]
    pub mod rust {
        pub use crate::code::rust::{
            analysis::analyze,
            ast::{RustNode, RustParameter},
            symbols::{RustSymbol, RustSymbolKind, RustSymbolTable},
        };
    }
    #[cfg(feature = "javascript")]
    pub mod javascript {
        pub use crate::code::javascript::{
            analysis::analyze,
            ast::{
                JavaScriptImportSpecifier, JavaScriptNode, JavaScriptParameter,
                JavaScriptVariableKind,
            },
            symbols::{JavaScriptSymbol, JavaScriptSymbolKind, JavaScriptSymbolTable},
        };
    }
    #[cfg(feature = "cpp")]
    pub mod cpp {
        pub use crate::code::cpp::{
            analysis::analyze,
            ast::{CppNode, CppParameter},
            symbols::{CppSymbol, CppSymbolKind, CppSymbolTable},
        };
    }
    #[cfg(feature = "java")]
    pub mod java {
        pub use crate::code::java::{
            analysis::analyze,
            ast::{JavaImport, JavaNode, JavaPackage, JavaParameter},
            symbols::{JavaSymbol, JavaSymbolKind, JavaSymbolTable},
        };
    }
    #[cfg(feature = "python")]
    pub mod python {
        pub use crate::code::python::{
            analysis::analyze,
            ast::{PythonImport, PythonNode, PythonParameter},
            symbols::{PythonSymbol, PythonSymbolKind, PythonSymbolTable},
        };
    }
}

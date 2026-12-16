#[cfg(not(feature = "pdf"))]
use super::parser::pdf_feature_disabled;
use super::{errors::ConvertError, format::Format, value::OmniValue};

pub(super) fn read(fmt: Format, input: &[u8]) -> Result<OmniValue, ConvertError> {
    #[cfg(omni_code)]
    if fmt.is_code() {
        return super::sitter::parser::read(fmt, input, usize::MAX);
    }
    match fmt {
        #[cfg(any(feature = "jpeg", feature = "png", feature = "webp", feature = "tiff"))]
        Format::Jpeg | Format::Png | Format::Webp | Format::Tiff if super::raster::handles(fmt) => {
            super::raster::decode_image(fmt, input).and_then(super::raster::to_value)
        }
        #[cfg(feature = "mp3")]
        Format::Mp3 => crate::media::mp3::parse_omni(input),
        #[cfg(feature = "mp4")]
        Format::Mp4 => crate::media::mp4::parse_omni(input),
        #[cfg(feature = "mkv")]
        Format::Mkv => crate::media::mkv::parse_omni(input),
        #[cfg(feature = "obj")]
        Format::Obj => super::geometry::read_geometry(fmt, input).map(super::geometry::model_value),
        #[cfg(feature = "dxf")]
        Format::Dxf => super::geometry::read_geometry(fmt, input).map(super::geometry::model_value),
        #[cfg(feature = "glb")]
        Format::Glb => super::geometry::read_geometry(fmt, input).map(super::geometry::model_value),
        #[cfg(feature = "ply")]
        Format::Ply => super::geometry::read_geometry(fmt, input).map(super::geometry::model_value),
        #[cfg(feature = "step")]
        Format::Step => {
            super::geometry::read_geometry(fmt, input).map(super::geometry::model_value)
        }
        #[cfg(feature = "iges")]
        Format::Iges => {
            super::geometry::read_geometry(fmt, input).map(super::geometry::model_value)
        }
        #[cfg(feature = "docx")]
        Format::Docx => crate::desktop::docx::read(input),
        #[cfg(feature = "ods")]
        Format::Ods => crate::desktop::ods::read(input),
        #[cfg(feature = "odt")]
        Format::Odt => crate::desktop::odt::read(input),
        #[cfg(feature = "xlsx")]
        Format::Xlsx => crate::desktop::xlsx::read(input),
        #[cfg(feature = "csv")]
        Format::Csv => crate::desktop::csv::parser::parse_csv_omni(input),
        #[cfg(feature = "html")]
        Format::Html => crate::desktop::html::parser::parse_html_omni(input),
        #[cfg(feature = "ini")]
        Format::Ini => crate::desktop::ini::parser::parse_ini_omni(input),
        #[cfg(feature = "json")]
        Format::Json => crate::desktop::json::parser::parse_json_omni(input),
        #[cfg(feature = "markdown")]
        Format::Markdown => crate::desktop::markdown::parser::parse_markdown_omni(input),
        #[cfg(feature = "pdf")]
        Format::Pdf => super::reader::read_native_pdf(input),
        #[cfg(not(feature = "pdf"))]
        Format::Pdf => Err(pdf_feature_disabled()),
        #[cfg(feature = "toml")]
        Format::Toml => crate::desktop::toml::parser::parse_toml_omni(input),
        #[cfg(feature = "txt")]
        Format::Txt => crate::desktop::txt::parser::parse(input),
        #[cfg(feature = "xml")]
        Format::Xml => crate::desktop::xml::parser::parse_xml_omni(input),
        #[cfg(feature = "yaml")]
        Format::Yaml => crate::desktop::yaml::parser::parse_yaml_omni(input),
        #[cfg(feature = "aac")]
        Format::Aac => crate::media::aac::parse_omni(input),
        #[cfg(feature = "m4a")]
        Format::M4a => crate::media::m4a::parse_omni(input),
        #[cfg(feature = "mov")]
        Format::Mov => crate::media::mov::parse_omni(input),
        #[cfg(feature = "ogg")]
        Format::Ogg => crate::media::ogg::parse_omni(input),
        #[cfg(feature = "opus")]
        Format::Opus => crate::media::opus::parse_omni(input),
        #[cfg(feature = "webm")]
        Format::Webm => crate::media::webm::parse_omni(input),
        #[cfg(feature = "svg")]
        Format::Svg => crate::media::svg::parse_omni(input),
        #[cfg(feature = "pdml")]
        Format::Pdml => crate::desktop::pdml::parser::parse(input),
        #[cfg(feature = "flac")]
        Format::Flac => crate::media::flac::decode::parse_omni(input),
        #[cfg(feature = "aiff")]
        Format::Aiff => crate::media::aiff::parser::parse_omni(input),
        #[cfg(feature = "wav")]
        Format::Wav => crate::media::wave::codec::parse(input),
        #[cfg(feature = "tsv")]
        Format::Tsv => crate::desktop::tsv::parse_tsv(input),
        #[cfg(feature = "stl")]
        Format::Stl => crate::mesh::stl::parser::parse_omni(input),
        unsupported => Err(unavailable_input(unsupported, input)),
    }
}

pub(super) fn validate(fmt: Format, input: &[u8]) -> Result<(), ConvertError> {
    #[cfg(omni_code)]
    if fmt.is_code() {
        return super::sitter::parser::validate(fmt, input);
    }
    match fmt {
        #[cfg(any(feature = "jpeg", feature = "png", feature = "webp", feature = "tiff"))]
        Format::Jpeg | Format::Png | Format::Webp | Format::Tiff if super::raster::handles(fmt) => {
            super::raster::decode_image(fmt, input).map(|_| ())
        }
        #[cfg(feature = "mp3")]
        Format::Mp3 => crate::media::mp3::parse_omni(input).map(|_| ()),
        #[cfg(feature = "mp4")]
        Format::Mp4 => crate::media::mp4::parse_omni(input).map(|_| ()),
        #[cfg(feature = "mkv")]
        Format::Mkv => crate::media::mkv::parse_omni(input).map(|_| ()),
        #[cfg(feature = "obj")]
        Format::Obj => super::geometry::read_geometry(fmt, input).map(|_| ()),
        #[cfg(feature = "dxf")]
        Format::Dxf => super::geometry::read_geometry(fmt, input).map(|_| ()),
        #[cfg(feature = "glb")]
        Format::Glb => super::geometry::read_geometry(fmt, input).map(|_| ()),
        #[cfg(feature = "ply")]
        Format::Ply => super::geometry::read_geometry(fmt, input).map(|_| ()),
        #[cfg(feature = "step")]
        Format::Step => super::geometry::read_geometry(fmt, input).map(|_| ()),
        #[cfg(feature = "iges")]
        Format::Iges => super::geometry::read_geometry(fmt, input).map(|_| ()),
        #[cfg(feature = "docx")]
        Format::Docx => crate::desktop::docx::read(input).map(|_| ()),
        #[cfg(feature = "ods")]
        Format::Ods => crate::desktop::ods::read(input).map(|_| ()),
        #[cfg(feature = "odt")]
        Format::Odt => crate::desktop::odt::read(input).map(|_| ()),
        #[cfg(feature = "xlsx")]
        Format::Xlsx => crate::desktop::xlsx::read(input).map(|_| ()),
        #[cfg(feature = "csv")]
        Format::Csv => crate::desktop::csv::parser::validate_csv_omni(input),
        #[cfg(feature = "html")]
        Format::Html => crate::desktop::html::parser::validate_html_omni(input),
        #[cfg(feature = "ini")]
        Format::Ini => crate::desktop::ini::parser::validate_ini_omni(input),
        #[cfg(feature = "json")]
        Format::Json => crate::desktop::json::parser::validate_json_omni(input),
        #[cfg(feature = "markdown")]
        Format::Markdown => crate::desktop::markdown::parser::validate_markdown_omni(input),
        #[cfg(feature = "pdf")]
        Format::Pdf => super::reader::validate_native_pdf(input),
        #[cfg(not(feature = "pdf"))]
        Format::Pdf => Err(pdf_feature_disabled()),
        #[cfg(feature = "toml")]
        Format::Toml => crate::desktop::toml::parser::validate_toml_omni(input),
        #[cfg(feature = "txt")]
        Format::Txt => crate::desktop::txt::parser::validate(input),
        #[cfg(feature = "xml")]
        Format::Xml => crate::desktop::xml::parser::validate_xml_omni(input),
        #[cfg(feature = "yaml")]
        Format::Yaml => crate::desktop::yaml::parser::validate_yaml_omni(input),
        #[cfg(feature = "aac")]
        Format::Aac => crate::media::aac::validate(input),
        #[cfg(feature = "m4a")]
        Format::M4a => crate::media::m4a::validate(input),
        #[cfg(feature = "mov")]
        Format::Mov => crate::media::mov::validate(input),
        #[cfg(feature = "ogg")]
        Format::Ogg => crate::media::ogg::validate(input),
        #[cfg(feature = "opus")]
        Format::Opus => crate::media::opus::validate(input),
        #[cfg(feature = "webm")]
        Format::Webm => crate::media::webm::validate(input),
        #[cfg(feature = "svg")]
        Format::Svg => crate::media::svg::validate(input),
        #[cfg(feature = "pdml")]
        Format::Pdml => crate::desktop::pdml::parser::validate(input),
        #[cfg(feature = "flac")]
        Format::Flac => crate::media::flac::decode::validate_omni(input),
        #[cfg(feature = "aiff")]
        Format::Aiff => crate::media::aiff::parser::validate(input),
        #[cfg(feature = "wav")]
        Format::Wav => crate::media::wave::codec::validate(input),
        #[cfg(feature = "tsv")]
        Format::Tsv => crate::desktop::tsv::validate_tsv(input),
        #[cfg(feature = "stl")]
        Format::Stl => crate::mesh::stl::parser::validate_omni(input),
        unsupported => Err(unavailable_input(unsupported, input)),
    }
}

pub(super) fn write(fmt: Format, value: &OmniValue) -> Result<Vec<u8>, ConvertError> {
    match fmt {
        #[cfg(any(feature = "jpeg", feature = "png", feature = "webp", feature = "tiff"))]
        Format::Jpeg | Format::Png | Format::Webp | Format::Tiff if super::raster::handles(fmt) => {
            return super::raster::from_value(value)
                .and_then(|image| super::raster::encode_image(fmt, &image));
        }
        #[cfg(feature = "mp3")]
        Format::Mp3 => return crate::media::mp3::write_omni(value),
        #[cfg(feature = "mp4")]
        Format::Mp4 => return crate::media::mp4::write_omni(value),
        #[cfg(feature = "mkv")]
        Format::Mkv => return crate::media::mkv::write_omni(value),
        #[cfg(feature = "docx")]
        Format::Docx => return crate::desktop::docx::write(value),
        #[cfg(feature = "ods")]
        Format::Ods => return crate::desktop::ods::write(value),
        #[cfg(feature = "odt")]
        Format::Odt => return crate::desktop::odt::write(value),
        #[cfg(feature = "xlsx")]
        Format::Xlsx => return crate::desktop::xlsx::write(value),
        #[cfg(feature = "wav")]
        Format::Wav => return crate::media::wave::codec::write(value),
        #[cfg(feature = "flac")]
        Format::Flac => return crate::media::flac::writer::write_omni(value),
        #[cfg(feature = "aiff")]
        Format::Aiff => return crate::media::aiff::write_omni(value),
        #[cfg(feature = "stl")]
        Format::Stl => return crate::mesh::stl::writer::write_omni(value),
        #[cfg(feature = "aac")]
        Format::Aac => return crate::media::aac::write_omni(value),
        #[cfg(feature = "m4a")]
        Format::M4a => return crate::media::m4a::write_omni(value),
        #[cfg(feature = "mov")]
        Format::Mov => return crate::media::mov::write_omni(value),
        #[cfg(feature = "ogg")]
        Format::Ogg => return crate::media::ogg::write_omni(value),
        #[cfg(feature = "opus")]
        Format::Opus => return crate::media::opus::write_omni(value),
        #[cfg(feature = "webm")]
        Format::Webm => return crate::media::webm::write_omni(value),
        _ => {}
    }
    write_text(fmt, value).map(String::into_bytes)
}

pub(super) fn write_text(fmt: Format, value: &OmniValue) -> Result<String, ConvertError> {
    #[cfg(omni_code)]
    if fmt.is_code() {
        if !fmt.enabled() {
            return Err(super::format::unavailable(fmt, "write"));
        }
        return super::writer::write_code(fmt, value);
    }
    match fmt {
        Format::Png
        | Format::Jpeg
        | Format::Webp
        | Format::Tiff
        | Format::Mp3
        | Format::Mp4
        | Format::Mkv
        | Format::Aac
        | Format::M4a
        | Format::Mov
        | Format::Ogg
        | Format::Opus
        | Format::Webm
            if fmt.enabled() =>
        {
            Err(ConvertError::structure(
                "binary media output requires format_bytes or convert",
            ))
        }
        Format::Docx | Format::Odt | Format::Ods | Format::Xlsx if fmt.enabled() => Err(
            ConvertError::structure("binary office documents require format_bytes or convert"),
        ),
        #[cfg(feature = "csv")]
        Format::Csv => crate::desktop::csv::writer::write_csv_omni(value),
        #[cfg(feature = "html")]
        Format::Html => crate::desktop::html::writer::write_html_omni(value),
        #[cfg(feature = "ini")]
        Format::Ini => crate::desktop::ini::writer::write_ini_omni(value),
        #[cfg(feature = "json")]
        Format::Json => crate::desktop::json::writer::write_json_omni(value),
        #[cfg(feature = "markdown")]
        Format::Markdown => crate::desktop::markdown::writer::write_markdown_omni(value),
        #[cfg(feature = "pdf")]
        Format::Pdf => crate::desktop::pdf::writer::write_pdf_omni(value),
        #[cfg(not(feature = "pdf"))]
        Format::Pdf => {
            let _ = value;
            Err(ConvertError::parse(
                "PDF support is disabled in this build (the \"pdf\" feature is off)".to_owned(),
            ))
        }
        #[cfg(feature = "toml")]
        Format::Toml => crate::desktop::toml::writer::write_toml_omni(value),
        #[cfg(feature = "txt")]
        Format::Txt => crate::desktop::txt::writer::write(value),
        #[cfg(feature = "xml")]
        Format::Xml => crate::desktop::xml::writer::write_xml_omni(value),
        #[cfg(feature = "yaml")]
        Format::Yaml => crate::desktop::yaml::writer::write_yaml_omni(value),
        #[cfg(feature = "svg")]
        Format::Svg => crate::media::svg::write_omni(value),
        #[cfg(feature = "pdml")]
        Format::Pdml => crate::desktop::pdml::parser::write(value),
        #[cfg(feature = "wav")]
        Format::Wav => Err(crate::media::wave::codec::text_error()),
        #[cfg(feature = "flac")]
        Format::Flac => Err(crate::media::flac::writer::text_error()),
        #[cfg(feature = "aiff")]
        Format::Aiff => Err(crate::media::aiff::parser::text_error()),
        #[cfg(feature = "tsv")]
        Format::Tsv => crate::desktop::tsv::write_tsv(value),
        #[cfg(feature = "stl")]
        Format::Stl => Err(crate::mesh::stl::writer::text_error()),
        _ => Err(super::format::unavailable(fmt, "write")),
    }
}

fn unavailable_input(format: Format, input: &[u8]) -> ConvertError {
    let reason = super::format::unavailable(format, "read");
    let message = reason.message().unwrap_or("unsupported format");
    ConvertError::unsupported_format(format!("{message} ({} bytes)", input.len()))
}

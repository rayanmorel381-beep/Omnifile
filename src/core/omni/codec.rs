//! Routes shared values and file bytes to the enabled native codecs.

#[cfg(not(feature = "pdf"))]
use super::parser::pdf_feature_disabled;
use super::{errors::ConvertError, format::Format, value::OmniValue};

pub(super) fn convert(
    from: Format,
    to: Format,
    input: &[u8],
) -> Option<Result<Vec<u8>, ConvertError>> {
    #[cfg(feature = "aiff")]
    if from == Format::Aiff && to == Format::Aiff {
        return Some(crate::media::aiff::parser::normalize(input));
    }
    #[cfg(all(feature = "aiff", feature = "wav"))]
    match (from, to) {
        (Format::Wav, Format::Aiff) => return Some(crate::media::aiff::parser::from_wave(input)),
        (Format::Aiff, Format::Wav) => return Some(crate::media::aiff::parser::to_wave(input)),
        _ => {}
    }
    #[cfg(feature = "flac")]
    if from == Format::Flac && to == Format::Flac {
        return Some(crate::media::flac::writer::normalize(input));
    }
    #[cfg(all(feature = "flac", feature = "wav"))]
    match (from, to) {
        (Format::Wav, Format::Flac) => return Some(crate::media::flac::writer::from_wave(input)),
        (Format::Flac, Format::Wav) => return Some(crate::media::flac::decode::to_wave(input)),
        _ => {}
    }
    #[cfg(feature = "wav")]
    if from == Format::Wav && to == Format::Wav {
        return Some(
            crate::media::wave::parse_wav(input)
                .and_then(|wave| crate::media::wave::write_wav(&wave)),
        );
    }
    None
}

pub(super) fn read(fmt: Format, input: &[u8]) -> Result<OmniValue, ConvertError> {
    match fmt {
        #[cfg(any(feature = "jpeg", feature = "png", feature = "webp"))]
        Format::Jpeg | Format::Png | Format::Webp if super::raster::handles(fmt) => {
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
        Format::Csv => crate::desktop::csv::parser::parse_csv_omni(input),
        Format::Html => crate::desktop::html::parser::parse_html_omni(input),
        Format::Ini => crate::desktop::ini::parser::parse_ini_omni(input),
        Format::Json => crate::desktop::json::parser::parse_json_omni(input),
        Format::Markdown => crate::desktop::markdown::parser::parse_markdown_omni(input),
        #[cfg(feature = "pdf")]
        Format::Pdf => super::reader::read_native_pdf(input),
        #[cfg(not(feature = "pdf"))]
        Format::Pdf => Err(pdf_feature_disabled()),
        Format::Toml => crate::desktop::toml::parser::parse_toml_omni(input),
        Format::Txt => crate::desktop::txt::parser::parse(input),
        Format::Xml => crate::desktop::xml::parser::parse_xml_omni(input),
        Format::Yaml => crate::desktop::yaml::parser::parse_yaml_omni(input),
        #[cfg(feature = "svg")]
        Format::Svg => crate::media::svg::read(input)
            .map_err(|error| ConvertError::parse(error.to_string()))
            .and_then(|bytes| {
                String::from_utf8(bytes).map_err(|error| ConvertError::parse(error.to_string()))
            })
            .map(OmniValue::String),
        #[cfg(feature = "pdml")]
        Format::Pdml => crate::desktop::pdml::parser::parse(input),
        #[cfg(feature = "flac")]
        Format::Flac => crate::media::flac::decode::parse_omni(input),
        #[cfg(feature = "aiff")]
        Format::Aiff => crate::media::aiff::parser::parse_omni(input),
        #[cfg(feature = "wav")]
        Format::Wav => crate::media::wave::wave::parse(input),
        #[cfg(feature = "tsv")]
        Format::Tsv => crate::desktop::tsv::parse_tsv(input),
        #[cfg(feature = "stl")]
        Format::Stl => crate::mesh::stl::parser::parse_omni(input),
        _ => Err(super::format::unavailable(fmt, "read")),
    }
}

pub(super) fn validate(fmt: Format, input: &[u8]) -> Result<(), ConvertError> {
    match fmt {
        #[cfg(any(feature = "jpeg", feature = "png", feature = "webp"))]
        Format::Jpeg | Format::Png | Format::Webp if super::raster::handles(fmt) => {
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
        Format::Csv => crate::desktop::csv::parser::validate_csv_omni(input),
        Format::Html => crate::desktop::html::parser::validate_html_omni(input),
        Format::Ini => crate::desktop::ini::parser::validate_ini_omni(input),
        Format::Json => crate::desktop::json::parser::validate_json_omni(input),
        Format::Markdown => crate::desktop::markdown::parser::validate_markdown_omni(input),
        #[cfg(feature = "pdf")]
        Format::Pdf => super::reader::validate_native_pdf(input),
        #[cfg(not(feature = "pdf"))]
        Format::Pdf => Err(pdf_feature_disabled()),
        Format::Toml => crate::desktop::toml::parser::validate_toml_omni(input),
        Format::Txt => crate::desktop::txt::parser::validate(input),
        Format::Xml => crate::desktop::xml::parser::validate_xml_omni(input),
        Format::Yaml => crate::desktop::yaml::parser::validate_yaml_omni(input),
        #[cfg(feature = "svg")]
        Format::Svg => crate::media::svg::read(input)
            .map(|_| ())
            .map_err(|error| ConvertError::parse(error.to_string())),
        #[cfg(feature = "pdml")]
        Format::Pdml => crate::desktop::pdml::parser::validate(input),
        #[cfg(feature = "flac")]
        Format::Flac => crate::media::flac::decode::validate_omni(input),
        #[cfg(feature = "aiff")]
        Format::Aiff => crate::media::aiff::parser::validate(input),
        #[cfg(feature = "wav")]
        Format::Wav => crate::media::wave::wave::validate(input),
        #[cfg(feature = "tsv")]
        Format::Tsv => crate::desktop::tsv::validate_tsv(input),
        #[cfg(feature = "stl")]
        Format::Stl => crate::mesh::stl::parser::validate_omni(input),
        _ => Err(super::format::unavailable(fmt, "read")),
    }
}

pub(super) fn write(fmt: Format, value: &OmniValue) -> Result<Vec<u8>, ConvertError> {
    match fmt {
        #[cfg(any(feature = "jpeg", feature = "png", feature = "webp"))]
        Format::Jpeg | Format::Png | Format::Webp if super::raster::handles(fmt) => {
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
        Format::Wav => return crate::media::wave::wave::write(value),
        #[cfg(feature = "flac")]
        Format::Flac => return crate::media::flac::writer::write_omni(value),
        #[cfg(feature = "aiff")]
        Format::Aiff => return crate::media::aiff::write_omni(value),
        #[cfg(feature = "stl")]
        Format::Stl => return crate::mesh::stl::writer::write_omni(value),
        #[cfg(feature = "svg")]
        Format::Svg => match value {
            OmniValue::String(text) => {
                return crate::media::svg::write(text.as_bytes())
                    .map_err(|error| ConvertError::parse(error.to_string()));
            }
            _ => {
                return Err(ConvertError::structure(
                    "SVG output requires an SVG text value",
                ));
            }
        },
        _ => {}
    }
    write_text(fmt, value).map(String::into_bytes)
}

pub(super) fn write_text(fmt: Format, value: &OmniValue) -> Result<String, ConvertError> {
    match fmt {
        Format::Png | Format::Jpeg | Format::Webp | Format::Mp3 | Format::Mp4 | Format::Mkv
            if fmt.enabled() =>
        {
            Err(ConvertError::structure(
                "binary media output requires format_bytes or convert",
            ))
        }
        Format::Docx | Format::Odt | Format::Ods | Format::Xlsx if fmt.enabled() => Err(
            ConvertError::structure("binary office documents require format_bytes or convert"),
        ),
        Format::Csv => crate::desktop::csv::writer::write_csv_omni(value),
        Format::Html => crate::desktop::html::writer::write_html_omni(value),
        Format::Ini => crate::desktop::ini::writer::write_ini_omni(value),
        Format::Json => crate::desktop::json::writer::write_json_omni(value),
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
        Format::Toml => crate::desktop::toml::writer::write_toml_omni(value),
        Format::Txt => crate::desktop::txt::writer::write(value),
        Format::Xml => crate::desktop::xml::writer::write_xml_omni(value),
        Format::Yaml => crate::desktop::yaml::writer::write_yaml_omni(value),
        #[cfg(feature = "pdml")]
        Format::Pdml => crate::desktop::pdml::parser::write(value),
        #[cfg(feature = "wav")]
        Format::Wav => Err(crate::media::wave::wave::text_error()),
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

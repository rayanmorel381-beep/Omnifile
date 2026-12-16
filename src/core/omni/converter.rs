#[cfg(all(feature = "markdown", feature = "txt"))]
use super::value::OmniValue;
#[cfg(feature = "txt")]
use super::value::field;
use super::{errors::ConvertError, format::Format, parser, value::workbook_to_table};
use std::io::{Read, Write};

#[cfg(feature = "pdf")]
use crate::desktop::pdf::writer::PdfImageAsset;

pub fn convert(from: Format, to: Format, input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    #[cfg(feature = "gltf")]
    if from == Format::Gltf && to == Format::Gltf {
        let document = crate::mesh::gltf::read(input)
            .map_err(|error| ConvertError::parse(error.to_string()))?;
        return crate::mesh::gltf::write(&document)
            .map_err(|error| ConvertError::parse(error.to_string()));
    }
    #[cfg(feature = "three_mf")]
    if from == Format::ThreeMf && to == Format::ThreeMf {
        let document = crate::mesh::three_mf::read(input)
            .map_err(|error| ConvertError::parse(error.to_string()))?;
        return crate::mesh::three_mf::write(&document)
            .map_err(|error| ConvertError::parse(error.to_string()));
    }
    if from == to
        && matches!(
            from,
            Format::Docx | Format::Odt | Format::Ods | Format::Xlsx
        )
    {
        parser::validate_bytes(from, input)?;
        return Ok(input.to_vec());
    }
    #[cfg(omni_code)]
    if from.is_code() && (from == to || (to == Format::Txt && to.enabled())) {
        return super::sitter::parser::validate(from, input).map(|()| input.to_vec());
    }
    #[cfg(feature = "aiff")]
    if from == Format::Aiff && to == Format::Aiff {
        return crate::media::aiff::parser::normalize(input);
    }
    #[cfg(all(feature = "aiff", feature = "wav"))]
    match (from, to) {
        (Format::Wav, Format::Aiff) => return wave_to_aiff(input),
        (Format::Aiff, Format::Wav) => return aiff_to_wave(input),
        _ => {}
    }
    #[cfg(feature = "flac")]
    if from == Format::Flac && to == Format::Flac {
        return crate::media::flac::writer::normalize(input);
    }
    #[cfg(all(feature = "flac", feature = "wav"))]
    match (from, to) {
        (Format::Wav, Format::Flac) => return wave_to_flac(input),
        (Format::Flac, Format::Wav) => return flac_to_wave(input),
        _ => {}
    }
    #[cfg(all(feature = "mp3", feature = "wav"))]
    if from == Format::Wav && to == Format::Mp3 {
        return wave_to_mp3(input);
    }
    #[cfg(feature = "wav")]
    if from == Format::Wav && to == Format::Wav {
        return crate::media::wave::parse_wav(input)
            .and_then(|wave| crate::media::wave::write_wav(&wave));
    }
    #[cfg(feature = "pdf")]
    if from == Format::Pdf && to == Format::Pdf {
        parser::validate_bytes(from, input)?;
        return Ok(input.to_vec());
    }
    #[cfg(feature = "pdf")]
    if from == Format::Pdf {
        return parser::format_bytes(
            to,
            &super::reader::read_pdf_for_conversion(input, "eng", false)?,
        );
    }
    #[cfg(feature = "pdf")]
    if from == Format::Markdown && to == Format::Pdf {
        return convert_with_pdf_images(from, to, input, &[]);
    }
    #[cfg(all(feature = "markdown", feature = "txt"))]
    if from == Format::Markdown && to == Format::Txt {
        let plain = crate::desktop::markdown::parser::markdown_text(input)?;
        return parser::format_bytes(to, &OmniValue::String(plain));
    }
    if matches!(
        to,
        Format::Wav
            | Format::Flac
            | Format::Stl
            | Format::Png
            | Format::Jpeg
            | Format::Webp
            | Format::Mp3
            | Format::Mp4
            | Format::Mkv
            | Format::Aac
            | Format::M4a
            | Format::Mov
            | Format::Ogg
            | Format::Opus
            | Format::Webm
            | Format::Tiff
    ) && from == Format::Json
    {
        parser::strict_validate_bytes(Format::Json, input)?;
    }
    #[cfg(any(feature = "obj", feature = "dxf", feature = "stl"))]
    if matches!(from, Format::Obj | Format::Dxf | Format::Stl)
        && matches!(to, Format::Csv | Format::Tsv)
    {
        return parser::format_bytes(
            to,
            &super::geometry::point_table(&super::geometry::read_geometry(from, input)?)?,
        );
    }
    #[cfg(all(
        feature = "glb",
        any(feature = "obj", feature = "dxf", feature = "stl", feature = "ply")
    ))]
    if matches!(to, Format::Glb)
        && matches!(from, Format::Obj | Format::Dxf | Format::Stl | Format::Ply)
    {
        let geometry = super::geometry::read_geometry(from, input)?;
        return crate::mesh::glb::write_geometry(&geometry)
            .map_err(|error| ConvertError::parse(error.to_string()));
    }
    #[cfg(all(
        feature = "ply",
        any(feature = "obj", feature = "dxf", feature = "stl", feature = "glb")
    ))]
    if matches!(to, Format::Ply)
        && matches!(from, Format::Obj | Format::Dxf | Format::Stl | Format::Glb)
    {
        let geometry = super::geometry::read_geometry(from, input)?;
        return crate::mesh::ply::write_geometry(&geometry)
            .map_err(|error| ConvertError::parse(error.to_string()));
    }
    #[cfg(all(
        feature = "obj",
        any(feature = "dxf", feature = "stl", feature = "ply", feature = "glb")
    ))]
    if matches!(to, Format::Obj)
        && matches!(from, Format::Dxf | Format::Stl | Format::Ply | Format::Glb)
    {
        let geometry = super::geometry::read_geometry(from, input)?;
        return crate::mesh::obj::write_geometry(&geometry)
            .map_err(|error| ConvertError::parse(error.to_string()));
    }
    #[cfg(all(feature = "gltf", feature = "glb"))]
    if from == Format::Gltf && to == Format::Glb {
        let geometry = crate::mesh::gltf::read_geometry(input)
            .map_err(|error| ConvertError::parse(error.to_string()))?;
        return crate::mesh::glb::write_geometry(&geometry)
            .map_err(|error| ConvertError::parse(error.to_string()));
    }
    #[cfg(all(feature = "three_mf", feature = "ply"))]
    if from == Format::ThreeMf && to == Format::Ply {
        let geometry = crate::mesh::three_mf::read_geometry(input)
            .map_err(|error| ConvertError::parse(error.to_string()))?;
        return crate::mesh::ply::write_geometry(&geometry)
            .map_err(|error| ConvertError::parse(error.to_string()));
    }
    #[cfg(all(feature = "ply", feature = "three_mf"))]
    if from == Format::Ply && to == Format::ThreeMf {
        let geometry = crate::mesh::ply::read_geometry(input)
            .map_err(|error| ConvertError::parse(error.to_string()))?;
        return crate::mesh::three_mf::write_geometry(&geometry)
            .map_err(|error| ConvertError::parse(error.to_string()));
    }
    #[cfg(any(feature = "png", feature = "jpeg", feature = "webp", feature = "tiff"))]
    if super::raster::handles(from) && super::raster::handles(to) {
        let image = super::raster::decode_image(from, input)?;
        if from == to {
            return Ok(input.to_vec());
        }
        return super::raster::encode_image(to, &image);
    }
    let value = parser::parse_bytes(from, input)?;
    #[cfg(all(feature = "txt", any(feature = "html", feature = "toml")))]
    if from == Format::Txt
        && let Some(text) = value.as_str()
    {
        match to {
            #[cfg(feature = "html")]
            Format::Html => {
                return crate::desktop::html::writer::write_from_plain_text(text)
                    .map(String::into_bytes);
            }
            #[cfg(feature = "toml")]
            Format::Toml => {
                return Ok(crate::desktop::toml::writer::write_from_plain_text(text).into_bytes());
            }
            _ => {}
        }
    }
    #[cfg(feature = "txt")]
    if matches!(from, Format::Docx | Format::Odt)
        && to == Format::Txt
        && let Some(text) = field(&value, "text").filter(|text| text.as_str().is_some())
    {
        return parser::format_bytes(to, text);
    }
    if matches!(from, Format::Xlsx | Format::Ods) && matches!(to, Format::Csv | Format::Tsv) {
        return parser::format_bytes(to, &workbook_to_table(&value)?);
    }
    parser::format_bytes(to, &value)
}

#[cfg(all(feature = "mp3", feature = "wav"))]
fn wave_to_mp3(input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    use std::process::{Command, Stdio};
    let mut child = Command::new("ffmpeg")
        .args([
            "-nostdin",
            "-v",
            "error",
            "-f",
            "wav",
            "-i",
            "pipe:0",
            "-f",
            "mp3",
            "-codec:a",
            "libmp3lame",
            "-b:a",
            "320k",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| ConvertError::parse(format!("WAV → MP3 requires ffmpeg: {error}")))?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| ConvertError::structure("cannot open ffmpeg input"))?;
    let input = input.to_vec();
    let feeder = std::thread::spawn(move || {
        let result = stdin.write_all(&input);
        drop(stdin);
        result
    });
    let output = child
        .wait_with_output()
        .map_err(|error| ConvertError::parse(format!("ffmpeg failed: {error}")))?;
    feeder
        .join()
        .map_err(|_| ConvertError::parse("ffmpeg input thread failed".to_owned()))?
        .map_err(|error| ConvertError::parse(format!("ffmpeg input failed: {error}")))?;
    if !output.status.success() {
        return Err(ConvertError::parse(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    crate::media::mp3::read(&output.stdout)
        .map_err(|error| ConvertError::parse(error.to_string()))?;
    Ok(output.stdout)
}

#[cfg(all(feature = "aiff", feature = "wav"))]
fn wave_to_aiff(input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    let wave = crate::media::wave::parse_wav(input)?;
    if wave.channels > 2 {
        return Err(ConvertError::structure(
            "WAVE conversion supports mono or stereo",
        ));
    }
    let mut pcm = wave.pcm.to_vec();
    swap_pcm_endian(&mut pcm, wave.bits_per_sample);
    crate::media::aiff::write_aiff(&crate::media::aiff::Aiff {
        channels: wave.channels,
        sample_rate: wave.sample_rate,
        bits_per_sample: wave.bits_per_sample,
        pcm: &pcm,
    })
}

#[cfg(all(feature = "aiff", feature = "wav"))]
fn aiff_to_wave(input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    let aiff = crate::media::aiff::parser::parse_aiff(input)?;
    if aiff.channels > 2 {
        return Err(ConvertError::structure(
            "WAVE conversion supports mono or stereo",
        ));
    }
    let mut pcm = aiff.pcm.to_vec();
    swap_pcm_endian(&mut pcm, aiff.bits_per_sample);
    crate::media::wave::write_wav(&crate::media::wave::Wave {
        channels: aiff.channels,
        sample_rate: aiff.sample_rate,
        bits_per_sample: aiff.bits_per_sample,
        pcm: &pcm,
    })
}

#[cfg(all(feature = "aiff", feature = "wav"))]
fn swap_pcm_endian(pcm: &mut [u8], depth: u16) {
    if depth == 8 {
        for byte in pcm {
            *byte ^= 0x80;
        }
    } else {
        for sample in pcm.chunks_exact_mut(usize::from(depth / 8)) {
            sample.reverse();
        }
    }
}

#[cfg(all(feature = "flac", feature = "wav"))]
fn wave_to_flac(input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    let wave = crate::media::wave::parse_wav(input)?;
    let width = usize::from(wave.bits_per_sample / 8);
    if wave.channels > 2 || wave.pcm.len() / width > crate::media::flac::decode::MAX_SAMPLES {
        return Err(ConvertError::structure(
            "WAVE conversion supports bounded mono or stereo PCM",
        ));
    }
    let samples = wave
        .pcm
        .chunks_exact(width)
        .map(|chunk| {
            if width == 1 {
                i32::from(chunk[0]) - 128
            } else {
                let mut bytes = if chunk[width - 1] & 128 != 0 {
                    [255; 4]
                } else {
                    [0; 4]
                };
                bytes[..width].copy_from_slice(chunk);
                i32::from_le_bytes(bytes)
            }
        })
        .collect();
    crate::media::flac::writer::write_flac(&crate::media::flac::FlacAudio {
        sample_rate: wave.sample_rate,
        channels: wave.channels as u8,
        bits_per_sample: wave.bits_per_sample as u8,
        samples,
    })
}

#[cfg(all(feature = "flac", feature = "wav"))]
fn flac_to_wave(input: &[u8]) -> Result<Vec<u8>, ConvertError> {
    let audio = crate::media::flac::decode::decode_flac(input)?;
    if audio.channels > 2 || !matches!(audio.bits_per_sample, 8 | 16 | 24 | 32) {
        return Err(ConvertError::structure(
            "WAVE conversion requires mono or stereo 8/16/24/32-bit PCM",
        ));
    }
    let width = usize::from(audio.bits_per_sample / 8);
    let mut pcm = Vec::with_capacity(audio.samples.len() * width);
    for sample in audio.samples {
        if width == 1 {
            pcm.push((sample + 128) as u8);
        } else {
            pcm.extend_from_slice(&sample.to_le_bytes()[..width]);
        }
    }
    crate::media::wave::write_wav(&crate::media::wave::Wave {
        channels: audio.channels.into(),
        sample_rate: audio.sample_rate,
        bits_per_sample: audio.bits_per_sample.into(),
        pcm: &pcm,
    })
}

pub fn convert_str(input: &str, from: Format, to: Format) -> Result<String, ConvertError> {
    String::from_utf8(convert(from, to, input.as_bytes())?)
        .map_err(|error| ConvertError::structure(error.to_string()))
}

pub fn convert_reader<R: Read>(
    from: Format,
    to: Format,
    reader: &mut R,
) -> Result<Vec<u8>, ConvertError> {
    let mut input = Vec::new();
    reader
        .read_to_end(&mut input)
        .map_err(|error| ConvertError::parse(error.to_string()))?;
    convert(from, to, &input)
}

pub fn convert_into_writer<W: Write>(
    from: Format,
    to: Format,
    input: &[u8],
    writer: &mut W,
) -> Result<(), ConvertError> {
    let output = convert(from, to, input)?;
    writer
        .write_all(&output)
        .map_err(|error| ConvertError::parse(error.to_string()))
}

pub fn convert_file(
    from: Format,
    to: Format,
    input: &std::path::Path,
    output: &std::path::Path,
) -> Result<(), ConvertError> {
    let bytes = std::fs::read(input).map_err(|error| ConvertError::parse(error.to_string()))?;
    let converted = convert(from, to, &bytes)?;
    std::fs::write(output, converted).map_err(|error| ConvertError::parse(error.to_string()))
}

#[cfg(feature = "pdf")]
pub fn convert_with_pdf_images(
    from: Format,
    to: Format,
    input: &[u8],
    assets: &[PdfImageAsset<'_>],
) -> Result<Vec<u8>, ConvertError> {
    if (from, to) != (Format::Markdown, Format::Pdf) {
        return Err(ConvertError::unsupported());
    }
    let layout = crate::desktop::pdf::layout::compose::compose(
        &crate::desktop::markdown::value::to_formatted_text(
            crate::desktop::markdown::parser::parse_rich_source(input)?,
        ),
        assets,
    )?;
    Ok(crate::desktop::pdf::writer::render(layout))
}

#[cfg(feature = "pdf")]
pub fn convert_pdf_with_ocr(
    input: &[u8],
    to: Format,
    languages: &str,
) -> Result<Vec<u8>, ConvertError> {
    if to == Format::Pdf {
        return Err(ConvertError::unsupported());
    }
    parser::format_bytes(
        to,
        &super::reader::read_pdf_for_conversion(input, languages, true)?,
    )
}

use super::lexer::LineCursor;
use super::value::IniValue;
use crate::core::omni::errors::{IniError, IniErrorKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IniLimits {
    pub max_sections: usize,
    pub max_keys_per_section: usize,
    pub max_key_len: usize,
    pub max_value_len: usize,
}

pub const DEFAULT_INI_LIMITS: IniLimits = IniLimits {
    max_sections: 1024,
    max_keys_per_section: 4096,
    max_key_len: 256,
    max_value_len: 64 * 1024,
};

pub struct IniParser<'a> {
    cursor: LineCursor<'a>,
    limits: IniLimits,
}

impl<'a> IniParser<'a> {
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self {
            cursor: LineCursor::new(bytes),
            limits: DEFAULT_INI_LIMITS,
        }
    }

    pub const fn limits(mut self, limits: IniLimits) -> Self {
        self.limits = limits;
        self
    }

    pub fn position(&self) -> usize {
        self.cursor.position()
    }

    pub fn parse(self) -> Result<Vec<IniValue<'a>>, IniError> {
        let mut out = Vec::new();
        self.scan(|item, _| {
            out.push(item);
            Ok(())
        })?;
        Ok(out)
    }

    pub fn validate(self) -> Result<(), IniError> {
        self.scan(|_, _| Ok(()))
    }

    fn scan(
        mut self,
        mut visit: impl FnMut(IniValue<'a>, usize) -> Result<(), IniError>,
    ) -> Result<(), IniError> {
        let mut sections_seen = 0usize;
        let mut keys_in_current = 0usize;

        while let Some(line) = self.cursor.next_line()? {
            if line.content.starts_with('[') {
                let section = parse_section(line.content, line.offset)?;
                if section.is_empty() {
                    return Err(IniError::new(IniErrorKind::EmptySectionName, line.offset));
                }
                sections_seen = sections_seen.saturating_add(1);
                if sections_seen > self.limits.max_sections {
                    return Err(IniError::new(
                        IniErrorKind::MaxSectionsExceeded,
                        line.offset,
                    ));
                }
                keys_in_current = 0;
                visit(IniValue::Section(section), line.offset)?;
            } else {
                let (key, value) = parse_entry(line.content, line.offset)?;
                if key.is_empty() {
                    return Err(IniError::new(IniErrorKind::InvalidKey, line.offset));
                }
                if key.len() > self.limits.max_key_len {
                    return Err(IniError::new(
                        IniErrorKind::MaxKeyLengthExceeded,
                        line.offset,
                    ));
                }
                if value.len() > self.limits.max_value_len {
                    return Err(IniError::new(
                        IniErrorKind::MaxValueLengthExceeded,
                        line.offset,
                    ));
                }
                keys_in_current = keys_in_current.saturating_add(1);
                if keys_in_current > self.limits.max_keys_per_section {
                    return Err(IniError::new(IniErrorKind::MaxKeysExceeded, line.offset));
                }
                visit(IniValue::Entry { key, value }, line.offset)?;
            }
        }

        Ok(())
    }
}

fn parse_section(content: &str, offset: usize) -> Result<&str, IniError> {
    let end = content
        .find(']')
        .ok_or(IniError::new(IniErrorKind::UnterminatedSection, offset))?;
    Ok(content[1..end].trim())
}

fn parse_entry(content: &str, offset: usize) -> Result<(&str, &str), IniError> {
    let sep = content
        .find('=')
        .ok_or(IniError::new(IniErrorKind::InvalidKey, offset))?;
    let key = content[..sep].trim();
    let value = content[sep + 1..].trim();
    Ok((key, value))
}

pub fn parse_ini(bytes: &[u8]) -> Result<Vec<IniValue<'_>>, IniError> {
    IniParser::new(bytes).parse()
}

pub fn validate_ini(bytes: &[u8]) -> Result<(), IniError> {
    IniParser::new(bytes).validate()
}

pub fn validate_ini_file(path: &std::path::Path) -> Result<(), IniError> {
    let bytes = std::fs::read(path).map_err(|_| IniError::new(IniErrorKind::IoError, 0))?;
    validate_ini(&bytes)
}

pub fn strict_validate_ini(bytes: &[u8]) -> Result<(), IniError> {
    use std::collections::BTreeSet;
    let mut sections = BTreeSet::new();
    let mut keys = BTreeSet::new();
    IniParser::new(bytes).scan(|entry, offset| {
        let duplicate = match entry {
            IniValue::Section(name) => {
                keys.clear();
                (!sections.insert(name)).then_some(IniErrorKind::DuplicateSection)
            }
            IniValue::Entry { key, .. } => {
                (!keys.insert(key)).then_some(IniErrorKind::DuplicateKey)
            }
        };
        duplicate.map_or(Ok(()), |kind| Err(IniError::new(kind, offset)))
    })
}

use crate::core::omni::{
    errors::ConvertError,
    errors::{parse_error_with_context, utf8_error},
    parser::Format,
    value::OmniValue,
};

pub(crate) fn parse_ini_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    let mut root = Vec::new();
    let mut section: Option<(String, Vec<(String, OmniValue)>)> = None;
    IniParser::new(input)
        .scan(|entry, _| {
            match entry {
                IniValue::Section(name) => {
                    if let Some((name, values)) = section.take() {
                        root.push((name, OmniValue::Map(values)));
                    }
                    section = Some((name.to_owned(), Vec::new()));
                }
                IniValue::Entry { key, value } => {
                    let target = section.as_mut().map_or(&mut root, |(_, entries)| entries);
                    target.push((key.to_owned(), OmniValue::String(value.to_owned())));
                }
            }
            Ok(())
        })
        .map_err(|error| {
            parse_error_with_context(
                Format::Ini,
                input,
                error.offset,
                format!("{:?}", error.kind),
            )
        })?;
    if let Some((name, values)) = section {
        root.push((name, OmniValue::Map(values)));
    }
    Ok(OmniValue::Map(root))
}

pub(crate) fn validate_ini_omni(input: &[u8]) -> Result<(), ConvertError> {
    crate::desktop::ini::validate_ini(input).map_err(|error| {
        let pos = error.line_column(input);
        ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
    })
}

pub(crate) fn describe_omni(input: &[u8]) -> Result<Vec<String>, ConvertError> {
    let text = core::str::from_utf8(input).map_err(|e| utf8_error(Format::Ini, input, e))?;
    let vals = crate::desktop::ini::parse_ini(input).map_err(|e| {
        parse_error_with_context(Format::Ini, input, e.offset, format!("{:?}", e.kind))
    })?;
    crate::desktop::ini::parser::IniParser::new(input)
        .limits(crate::desktop::ini::parser::DEFAULT_INI_LIMITS)
        .parse()
        .map_err(|e| {
            parse_error_with_context(Format::Ini, input, e.offset, format!("{:?}", e.kind))
        })?;
    let mut tags = Vec::new();
    for v in &vals {
        if v.is_section()
            && let Some(s) = v.as_section()
        {
            tags.push(s.to_owned());
        }
        if v.is_entry()
            && let Some((k, v)) = v.as_entry()
        {
            tags.push(format!("{}={}", k, v));
        }
    }
    if tags.is_empty() {
        tags.push(text.trim().to_owned());
    }
    Ok(tags)
}

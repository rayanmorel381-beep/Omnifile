use std::{collections::HashMap, rc::Rc};

use super::{
    super::encoding,
    super::parser::objects::Objects,
    super::parser::syntax::{Ref, Value},
    cmap::CMap,
};

#[derive(Default)]
pub(super) struct Fonts(HashMap<Ref, Rc<CMap>>);

#[derive(Clone, Default)]
pub(super) enum Font {
    #[default]
    Default,
    WinAnsi,
    Mapped(Rc<CMap>),
}

impl Fonts {
    pub(super) fn resolve(
        &mut self,
        objects: &Objects<'_>,
        resources: Option<&Value>,
        name: &[u8],
        remaining: &mut usize,
    ) -> Option<Font> {
        let Some(resources) = resources else {
            return Some(Font::Default);
        };

        objects.with_value(resources, |resources| {
            let Some(fonts) = resources.get(b"Font") else {
                return Some(Font::Default);
            };
            objects.with_value(fonts, |fonts| {
                let Some(font) = fonts.get(name) else {
                    return Some(Font::Default);
                };
                objects.with_value(font, |font| match font.get(b"ToUnicode") {
                    Some(Value::Ref(reference)) => {
                        let cmap = if let Some(cmap) = self.0.get(reference) {
                            cmap.clone()
                        } else {
                            if self.0.len() >= 256 {
                                return None;
                            }
                            let obj = objects.get(*reference)?;
                            let bytes = obj.decode()?;
                            let cmap = Rc::new(CMap::read(&bytes)?);
                            *remaining = remaining
                                .checked_sub(bytes.len())?
                                .checked_sub(cmap.weight())?;
                            self.0.insert(*reference, cmap.clone());
                            cmap
                        };
                        Some(Font::Mapped(cmap))
                    }
                    Some(_) => None,
                    None if font.get(b"Encoding").and_then(Value::name)
                        == Some(b"WinAnsiEncoding") =>
                    {
                        Some(Font::WinAnsi)
                    }
                    None => Some(Font::Default),
                })
            })
        })
    }
}

impl Font {
    pub(super) fn decode(&self, bytes: &[u8], limit: usize) -> Option<String> {
        match self {
            Font::Mapped(cmap) => cmap.decode(bytes, limit),
            Font::WinAnsi => Some(encoding::decode_win_ansi(bytes)),
            Font::Default => Some(normal_text(bytes)),
        }
    }
}

fn normal_text(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes.len().is_multiple_of(2) {
        let units = bytes[2..].chunks_exact(2);
        if bytes.starts_with(&[0xfe, 0xff]) {
            return String::from_utf16_lossy(
                &units
                    .map(|b| u16::from_be_bytes([b[0], b[1]]))
                    .collect::<Vec<_>>(),
            );
        }
        if bytes.starts_with(&[0xff, 0xfe]) {
            return String::from_utf16_lossy(
                &units
                    .map(|b| u16::from_le_bytes([b[0], b[1]]))
                    .collect::<Vec<_>>(),
            );
        }
    }
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .unwrap_or_else(|_| encoding::decode_win_ansi(bytes))
}

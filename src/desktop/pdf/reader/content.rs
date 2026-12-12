use std::collections::HashMap;

use super::{context::PageContext, position::Position};
use crate::desktop::pdf::layout::{
    geometry::Rect,
    page::{Image, Page, Run},
};

use super::{
    super::parser::lexer::{Cursor, skip_inline_image},
    super::parser::objects::Objects,
    super::parser::syntax::{self, Value},
    fonts::{Font, Fonts},
};

const MAX_LAYOUT_ITEMS: usize = 100_000;
const MAX_TEXT: usize = 16 * 1024 * 1024;
const MAX_CONTENT_BYTES: usize = 64 * 1024 * 1024;

pub(super) struct Text<'a, 'b> {
    objects: &'b Objects<'a>,
    fonts: Fonts,
    remaining: usize,
    text: String,
    layout: Option<Vec<Page>>,
    layout_items: usize,
}

impl<'a, 'b> Text<'a, 'b> {
    pub(super) fn new(objects: &'b Objects<'a>, collect_layout: bool) -> Self {
        Self {
            objects,
            fonts: Fonts::default(),
            remaining: MAX_CONTENT_BYTES,
            text: String::new(),
            layout: collect_layout.then(Vec::new),
            layout_items: 0,
        }
    }

    pub(super) fn finish(self) -> String {
        self.text
    }

    pub(super) fn finish_layout(self) -> Vec<Page> {
        self.layout.unwrap_or_default()
    }

    pub(super) fn page(
        &mut self,
        page: &Value,
        resources: Option<&Value>,
        bounds: Option<Rect>,
    ) -> Option<()> {
        if let Some(layout) = &mut self.layout {
            if layout.len() >= MAX_LAYOUT_ITEMS {
                return None;
            }
            layout.push(Page::new(bounds));
        }
        let mut state = PageContext::new(self.layout.is_some());
        let mut fonts = HashMap::new();
        match page.get(b"Contents") {
            Some(Value::Ref(reference)) => {
                let object = self.objects.get(*reference)?;
                if let Value::Array(items) = &object.value {
                    for item in items {
                        self.stream(item, resources, &mut fonts, &mut state)?;
                    }
                } else {
                    self.stream(&Value::Ref(*reference), resources, &mut fonts, &mut state)?;
                }
            }
            Some(Value::Array(items)) => {
                for item in items {
                    self.stream(item, resources, &mut fonts, &mut state)?;
                }
            }
            Some(Value::Null) | None => {}
            _ => return None,
        }
        Some(())
    }

    fn stream(
        &mut self,
        item: &Value,
        resources: Option<&Value>,
        fonts: &mut HashMap<Vec<u8>, Font>,
        state: &mut PageContext,
    ) -> Option<()> {
        let Value::Ref(reference) = item else {
            return None;
        };
        let object = self.objects.get(*reference)?;
        let data = object.decode()?;
        self.remaining = self.remaining.checked_sub(data.len())?;
        let mut cursor = Cursor::new(&data);
        let mut operands = Vec::new();
        while !cursor.is_eof() {
            cursor.skip_whitespace();
            if cursor.is_eof() {
                break;
            }
            let start = cursor.position();
            if let Some(word) = syntax::word(&mut cursor) {
                if let Some(position) = &mut state.position {
                    position.operator(word, &operands, state.in_text);
                }
                match word {
                    b"BT" => state.in_text = true,
                    b"ET" => state.in_text = false,
                    b"q" => {
                        if state.saved.len() >= 128 {
                            return None;
                        }
                        state.saved.push(state.font.clone());
                    }
                    b"Q" => state.font = state.saved.pop().unwrap_or_default(),
                    b"Tf" if state.in_text => {
                        if let [.., Value::Name(name), _] = operands.as_slice() {
                            if let Some(font) = fonts.get(name) {
                                state.font = font.clone();
                            } else {
                                let font = self.fonts.resolve(
                                    self.objects,
                                    resources,
                                    name,
                                    &mut self.remaining,
                                )?;
                                fonts.insert(name.clone(), font.clone());
                                state.font = font;
                            }
                        }
                    }
                    b"Tj" | b"'" | b"\"" if state.in_text => {
                        if let Some(Value::Bytes(bytes)) = operands.last() {
                            self.push(state, bytes)?;
                        }
                    }
                    b"TJ" if state.in_text => {
                        if let Some(Value::Array(items)) = operands.last() {
                            for item in items {
                                if let Value::Bytes(bytes) = item {
                                    self.push(state, bytes)?;
                                } else if item.real().is_some_and(|value| value != 0.0)
                                    && let Some(position) = &mut state.position
                                {
                                    position.unknown_advance();
                                }
                            }
                        }
                    }
                    b"Do" if state.position.is_some() => {
                        if let Some(Value::Name(name)) = operands.last() {
                            self.record_image(resources, name, state.position.as_ref()?)?;
                        }
                    }
                    b"BI" => skip_inline_image(&mut cursor)?,
                    _ if is_number(word) || matches!(word, b"true" | b"false" | b"null") => {
                        if operands.len() >= 256 {
                            return None;
                        }
                        operands.push(if state.position.is_some() {
                            syntax::real(word).map_or(Value::Atom, Value::Real)
                        } else {
                            Value::Atom
                        });
                        continue;
                    }
                    _ => {}
                }
                operands.clear();
            } else {
                debug_assert_eq!(cursor.position(), start);
                if operands.len() >= 256 {
                    return None;
                }
                operands.push(syntax::value(&mut cursor, 0)?);
            }
        }
        Some(())
    }

    fn push(&mut self, state: &mut PageContext, bytes: &[u8]) -> Option<()> {
        let text = state
            .font
            .decode(bytes, MAX_TEXT.checked_sub(self.text.len())?)?;
        self.append(&text, ' ')?;
        if let Some(position) = &mut state.position {
            if !text.is_empty() {
                let origin = position.origin();
                self.record()?.text.push(Run { text, origin });
            }
            if !bytes.is_empty() {
                position.unknown_advance();
            }
        }
        Some(())
    }

    fn record(&mut self) -> Option<&mut Page> {
        self.layout_items += 1;
        if self.layout_items > MAX_LAYOUT_ITEMS {
            return None;
        }
        self.layout.as_mut()?.last_mut()
    }

    fn record_image(
        &mut self,
        resources: Option<&Value>,
        name: &[u8],
        position: &Position,
    ) -> Option<()> {
        if let Some(matrix) = position.matrix()
            && let Some(resource) = resources
            && self.objects.with_value(resource, |resource| {
                self.objects
                    .with_value(resource.get(b"XObject")?, |images| {
                        self.objects.with_value(images.get(name)?, |image| {
                            Some(image.get(b"Subtype")?.name()? == b"Image")
                        })
                    })
            }) == Some(true)
        {
            self.record()?.images.push(Image {
                name: String::from_utf8_lossy(name).into_owned(),
                matrix,
            });
        }
        Some(())
    }

    fn append(&mut self, text: &str, separator: char) -> Option<()> {
        if !text.is_empty() {
            if self.text.len().checked_add(text.len())? >= MAX_TEXT {
                return None;
            }
            if !self.text.is_empty() {
                self.text.push(separator);
            }
            self.text.push_str(text);
        }
        Some(())
    }
}

fn is_number(word: &[u8]) -> bool {
    word.iter().any(u8::is_ascii_digit)
        && word
            .iter()
            .all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.'))
}

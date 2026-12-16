use super::{
    number::parse_number,
    string::{ParsedString, parse_string},
};
use crate::core::omni::errors::{JsonError, JsonErrorKind};
use crate::desktop::json::{
    parser::{DuplicateKeyPolicy, JsonParser},
    value::RawValue,
};
use std::{collections::BTreeSet, ops::Range};

pub(super) type MemberVisitor<'a> = dyn FnMut(&str, Range<usize>) + 'a;

impl<'a> JsonParser<'a> {
    pub(super) fn parse_value(
        &mut self,
        depth: usize,
        materialize: bool,
        visit: &mut Option<&mut MemberVisitor<'_>>,
    ) -> Result<RawValue<'a>, JsonError> {
        if depth > self.limits.max_depth {
            return Err(self.at(JsonErrorKind::MaxDepthExceeded));
        }
        self.nodes_seen = self.nodes_seen.saturating_add(1);
        if self.nodes_seen > self.limits.max_node_count {
            return Err(self.at(JsonErrorKind::MaxNodeCountExceeded));
        }
        let offset = self.cursor.position();
        match self.cursor.peek() {
            Some(b'{') => self.parse_object(depth + 1, materialize, visit),
            Some(b'[') => self.parse_array(depth + 1, materialize, visit),
            Some(b'"') => self.quoted(materialize).map(RawValue::String),
            Some(b't') => self
                .cursor
                .expect_bytes(b"true")
                .map(|()| RawValue::Bool(true)),
            Some(b'f') => self
                .cursor
                .expect_bytes(b"false")
                .map(|()| RawValue::Bool(false)),
            Some(b'n') => self.cursor.expect_bytes(b"null").map(|()| RawValue::Null),
            Some(b'-' | b'0'..=b'9') => {
                parse_number(&mut self.cursor).map(|lexeme| RawValue::Number { lexeme, offset })
            }
            Some(_) => Err(self.at(JsonErrorKind::UnexpectedToken)),
            None => Err(self.at(JsonErrorKind::Eof)),
        }
    }

    fn at(&self, kind: JsonErrorKind) -> JsonError {
        JsonError::new(kind, self.cursor.position())
    }

    fn quoted(&mut self, decode: bool) -> Result<ParsedString<'a>, JsonError> {
        let value = parse_string(&mut self.cursor, decode)?;
        if value.raw.len() > self.limits.max_string_len {
            return Err(self.at(JsonErrorKind::MaxStringLengthExceeded));
        }
        Ok(value)
    }

    fn parse_object(
        &mut self,
        depth: usize,
        materialize: bool,
        visit: &mut Option<&mut MemberVisitor<'_>>,
    ) -> Result<RawValue<'a>, JsonError> {
        self.cursor.consume(b'{')?;
        self.cursor.skip_ws();
        let mut fields = Vec::new();
        if self.cursor.try_consume(b'}') {
            return Ok(RawValue::Object(fields));
        }
        let reject = self.limits.duplicate_key_policy == DuplicateKeyPolicy::Reject;
        let mut seen = BTreeSet::new();
        let mut count = 0;
        loop {
            let key = self.quoted(materialize || reject || (depth == 1 && visit.is_some()))?;
            let key_offset = key.start;
            let name = key.text();
            if reject && !seen.insert(name.clone()) {
                return Err(JsonError::new(
                    JsonErrorKind::DuplicateObjectKey,
                    key_offset,
                ));
            }
            self.cursor.skip_ws();
            self.cursor.consume(b':')?;
            self.cursor.skip_ws();
            let start = self.cursor.position();
            let value = self.parse_value(depth, materialize, visit)?;
            if depth == 1
                && let Some(visit) = visit.as_deref_mut()
            {
                visit(&name, start..self.cursor.position());
            }
            if materialize {
                fields.push((name, value));
            }
            count += 1;
            if count > self.limits.max_object_len {
                return Err(self.at(JsonErrorKind::MaxObjectLengthExceeded));
            }
            if self.end_or_comma(b'}')? {
                return Ok(RawValue::Object(fields));
            }
        }
    }

    fn parse_array(
        &mut self,
        depth: usize,
        materialize: bool,
        visit: &mut Option<&mut MemberVisitor<'_>>,
    ) -> Result<RawValue<'a>, JsonError> {
        self.cursor.consume(b'[')?;
        self.cursor.skip_ws();
        let mut items = Vec::new();
        if self.cursor.try_consume(b']') {
            return Ok(RawValue::Array(items));
        }
        let mut count = 0;
        loop {
            let value = self.parse_value(depth, materialize, visit)?;
            if materialize {
                items.push(value);
            }
            count += 1;
            if count > self.limits.max_array_len {
                return Err(self.at(JsonErrorKind::MaxArrayLengthExceeded));
            }
            if self.end_or_comma(b']')? {
                return Ok(RawValue::Array(items));
            }
        }
    }

    fn end_or_comma(&mut self, end: u8) -> Result<bool, JsonError> {
        self.cursor.skip_ws();
        if self.cursor.try_consume(b',') {
            self.cursor.skip_ws();
            Ok(false)
        } else {
            self.cursor.consume(end).map(|()| true)
        }
    }
}

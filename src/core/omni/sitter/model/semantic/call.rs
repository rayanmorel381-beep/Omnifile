use crate::core::omni::sitter::model::export::record;

use crate::core::omni::sitter::model::source::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    id: u64,
    span: Span,
    name: String,
    caller: Option<u64>,
    target: Option<u64>,
    arguments: Vec<Span>,
    receiver: Option<Span>,
    receiver_type: Option<String>,
}

impl Call {
    pub fn new(id: u64, span: Span, name: impl Into<String>) -> Self {
        Self {
            id,
            span,
            name: name.into(),
            caller: None,
            target: None,
            arguments: Vec::new(),
            receiver: None,
            receiver_type: None,
        }
    }

    pub fn add_argument(&mut self, span: Span) {
        self.arguments.push(span);
    }

    pub fn set_receiver(&mut self, span: Span) {
        self.receiver = Some(span);
    }

    pub fn set_receiver_type(&mut self, type_name: impl Into<String>) {
        self.receiver_type = Some(type_name.into());
    }
}

record!(Call {
    arguments,
    caller,
    id,
    name,
    receiver,
    receiver_type,
    span,
    target
});

use super::document::Analysis;
use crate::core::omni::{ast::AstNode, format::Format, value::OmniValue};

pub(crate) trait Encode {
    fn encode(self) -> OmniValue;
}

macro_rules! record {
    ($record:ident { $($field:ident),+ $(,)? }) => {
        impl $crate::core::omni::sitter::model::export::Encode for $record {
            fn encode(self) -> $crate::core::omni::value::OmniValue {
                use $crate::core::omni::value::OmniValue;
                let Self { $($field),+ } = self;
                OmniValue::Map(vec![$((stringify!($field).into(), $field.encode())),+])
            }
        }
    };
}

macro_rules! variant {
    ($kind:ident { $($name:ident),+ $(,)? }) => {
        impl $crate::core::omni::sitter::model::export::Encode for $kind {
            fn encode(self) -> $crate::core::omni::value::OmniValue {
                let name = match self { $(Self::$name => stringify!($name)),+ };
                $crate::core::omni::value::OmniValue::String(name.into())
            }
        }
    };
}
pub(crate) use {record, variant};

impl Encode for String {
    fn encode(self) -> OmniValue {
        OmniValue::String(self)
    }
}

impl Encode for bool {
    fn encode(self) -> OmniValue {
        OmniValue::Bool(self)
    }
}

impl Encode for u32 {
    fn encode(self) -> OmniValue {
        OmniValue::Integer(i64::from(self))
    }
}

impl Encode for u64 {
    fn encode(self) -> OmniValue {
        match i64::try_from(self) {
            Ok(number) => OmniValue::Integer(number),
            Err(_) => OmniValue::String(self.to_string()),
        }
    }
}

impl<T: Encode> Encode for Vec<T> {
    fn encode(self) -> OmniValue {
        OmniValue::Array(self.into_iter().map(Encode::encode).collect())
    }
}

impl<T: Encode> Encode for Option<T> {
    fn encode(self) -> OmniValue {
        self.map_or(OmniValue::Null, Encode::encode)
    }
}

fn tagged(name: &str, value: OmniValue) -> OmniValue {
    OmniValue::Map(vec![(name.into(), value)])
}

impl Encode for AstNode {
    fn encode(self) -> OmniValue {
        use AstNode::*;
        match self {
            Module(module) => tagged("Module", module.encode()),
            Function(function) => tagged("Function", function.encode()),
            Expression(expression) => tagged("Expression", expression.encode()),
            Symbol(symbol) => tagged("Symbol", symbol.encode()),
            Type(ty) => tagged("Type", ty.encode()),
            Statement { span, text } => tagged(
                "Statement",
                OmniValue::Map(vec![
                    ("span".into(), span.encode()),
                    ("text".into(), text.encode()),
                ]),
            ),
            Block { span, statements } => tagged(
                "Block",
                OmniValue::Map(vec![
                    ("span".into(), span.encode()),
                    ("statements".into(), statements.encode()),
                ]),
            ),
            Declaration {
                span,
                name,
                kind,
                children,
            } => tagged(
                "Declaration",
                OmniValue::Map(vec![
                    ("children".into(), children.encode()),
                    ("kind".into(), kind.encode()),
                    ("name".into(), name.encode()),
                    ("span".into(), span.encode()),
                ]),
            ),
            Syntax {
                span,
                kind,
                children,
            } => tagged(
                "Syntax",
                OmniValue::Map(vec![
                    ("children".into(), children.encode()),
                    ("kind".into(), kind.encode()),
                    ("span".into(), span.encode()),
                ]),
            ),
            Unknown { span, kind, text } => tagged(
                "Unknown",
                OmniValue::Map(vec![
                    ("kind".into(), kind.encode()),
                    ("span".into(), span.encode()),
                    ("text".into(), text.encode()),
                ]),
            ),
        }
    }
}

pub(in crate::core::omni) fn document(
    format: Format,
    source: &str,
    nodes: Vec<OmniValue>,
    analysis: Analysis,
) -> OmniValue {
    OmniValue::Map(vec![
        ("language".into(), OmniValue::String(format.as_str().into())),
        ("source".into(), OmniValue::String(source.into())),
        ("nodes".into(), OmniValue::Array(nodes)),
        ("analysis".into(), analysis.encode()),
    ])
}

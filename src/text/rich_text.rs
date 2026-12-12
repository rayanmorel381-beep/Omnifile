//! Source-neutral text, lists, tables and image references for desktop documents.

pub(crate) enum Block {
    Document {
        children: Vec<Block>,
    },
    Heading {
        level: u8,
        text: String,
    },
    Paragraph {
        spans: Vec<Span>,
    },
    List {
        ordered: bool,
        items: Vec<Block>,
    },
    ListItem {
        children: Vec<Span>,
    },
    CodeBlock {
        content: String,
    },
    ThematicBreak,
    BlockQuote {
        children: Vec<Block>,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
}

pub(crate) enum Span {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Link { text: String, url: String },
    Image { alt: String, url: String },
}

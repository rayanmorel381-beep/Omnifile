#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfValue {
    Document {
        version: (u8, u8),
        page_count: usize,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum PdfContent {
    Text(PdfTextRun),
    Rectangle {
        x: f64,
        y: f64,
        width: f32,
        height: f32,
        color: PdfColor,
    },
    Image(PdfImageRef),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PdfTextRun {
    pub text: String,
    pub encoded: Vec<u8>,
    pub font: PdfFontRef,
    pub size: f32,
    pub x: f64,
    pub y: f64,
    pub color: PdfColor,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PdfColor {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PdfFontRef {
    pub resource: String,
    pub family: String,
    pub bold: bool,
    pub italic: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PdfImageRef {
    pub resource: String,
    pub matrix: [f64; 6],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PdfPageContent {
    pub contents: Vec<PdfContent>,
    pub width: f32,
    pub height: f32,
}

impl PdfValue {
    pub fn is_document(&self) -> bool {
        matches!(self, PdfValue::Document { .. })
    }

    pub fn version(&self) -> (u8, u8) {
        match self {
            PdfValue::Document { version, .. } => *version,
        }
    }

    pub fn page_count(&self) -> usize {
        match self {
            PdfValue::Document { page_count, .. } => *page_count,
        }
    }
}

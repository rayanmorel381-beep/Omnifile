use tree_sitter::{Language, Parser, Tree};

pub(super) struct TreeSitterParserWrapper {
    parser: Parser,
    language: Language,
}

impl TreeSitterParserWrapper {
    pub(super) fn new(language: Language) -> Result<Self, String> {
        let mut parser = Parser::new();
        parser
            .set_language(&language)
            .map_err(|error| error.to_string())?;
        Ok(Self { parser, language })
    }

    pub(super) fn parse(&mut self, source: &str) -> Result<Tree, String> {
        let abi_version = self.language.abi_version();
        self.parser.parse(source, None).ok_or_else(|| {
            format!("Tree-sitter parse failed for grammar ABI version {abi_version}")
        })
    }
}

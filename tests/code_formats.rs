#![cfg(feature = "code")]

use omnifile::api::{
    Format, OmniValue, convert_str, describe, parse, parse_max_depth, render, strict_validate,
};

const EXAMPLES: [(Format, &str, &str); 15] = [
    (Format::C, "test.c", "int main(void) { return 0; }\n"),
    (
        Format::Cobol,
        "test.cbl",
        "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO.\n       PROCEDURE DIVISION.\n           DISPLAY 'HELLO'.\n           STOP RUN.\n",
    ),
    (
        Format::Cpp,
        "test.cpp",
        "template<class T> T add(T a, T b) { return a + b; }\n",
    ),
    (
        Format::Cuda,
        "test.cu",
        "__global__ void saxpy(float* x) { x[threadIdx.x] *= 2; }\nvoid launch(float* x) { saxpy<<<1,32>>>(x); }\n",
    ),
    (
        Format::Java,
        "Test.java",
        "class Test { int value() { return 0; } }\n",
    ),
    (
        Format::JavaScript,
        "test.js",
        "export const message = 'été';\n",
    ),
    (
        Format::OpenCl,
        "test.cl",
        "__kernel void saxpy(__global float *x) { x[get_global_id(0)] *= 2; }\n",
    ),
    (
        Format::Python,
        "test.py",
        "def add(a, b):\n    return a + b\n",
    ),
    (Format::Ruby, "test.rb", "def add(a, b)\n  a + b\nend\n"),
    (
        Format::Rust,
        "test.rs",
        "fn sum(a: i32, b: i32) -> i32 { a + b }\r\n",
    ),
    (
        Format::Sql,
        "test.sql",
        "SELECT id, name FROM users WHERE id > 3;\n",
    ),
    (
        Format::Swift,
        "test.swift",
        "func sum(_ a: Int, _ b: Int) -> Int { a + b }\n",
    ),
    (
        Format::Tsql,
        "test.tsql",
        "SELECT TOP (3) [name] FROM [dbo].[users];\nGO\n",
    ),
    (
        Format::TypeScript,
        "test.ts",
        "interface User { name: string }\nconst user: User = {name: 'été'};\n",
    ),
    (
        Format::Tsx,
        "test.tsx",
        "export const App = () => <div>Hello</div>;\n",
    ),
];

fn field<'a>(value: &'a OmniValue, name: &str) -> &'a OmniValue {
    let OmniValue::Map(fields) = value else {
        panic!("expected map")
    };
    &fields.iter().find(|(key, _)| key == name).expect(name).1
}

#[test]
fn grammars_are_reached_from_the_public_facade() {
    for (format, file, source) in EXAMPLES {
        assert_eq!(Format::from_path(file.as_ref()), Some(format));
        assert!(format.supports_strict_validation());
        strict_validate(format, source).unwrap_or_else(|error| panic!("{file}: {error}"));
        let doc = parse(format, source).unwrap_or_else(|error| panic!("{file}: {error}"));
        let OmniValue::Array(nodes) = field(&doc, "nodes") else {
            panic!("{file}: no CST")
        };
        assert!(nodes.len() > 5, "{file}: {:?}", nodes);
        let analysis = field(&doc, "analysis");
        assert!(field(analysis, "ast").as_map().is_some(), "{file}: no AST");
        assert!(
            !field(field(analysis, "tokens"), "tokens")
                .as_array()
                .unwrap()
                .is_empty(),
            "{file}: no tokens"
        );
        assert!(
            field(field(analysis, "boundaries"), "boundaries")
                .as_array()
                .unwrap()
                .len()
                > 1,
            "{file}: no partitions"
        );
        assert!(matches!(field(&nodes[1], "parent"), OmniValue::Integer(0)));
        assert_eq!(render(format, &doc).unwrap(), source);
        assert_eq!(convert_str(source, format, format).unwrap(), source);
        assert!(
            describe(format, source)
                .unwrap()
                .iter()
                .any(|tag| tag.starts_with("syntax_nodes="))
        );
    }
}

#[cfg(feature = "json")]
#[test]
fn json_roundtrip_keeps_the_exact_original_source() {
    for (format, _, source) in EXAMPLES {
        let json = convert_str(source, format, Format::Json).unwrap();
        assert_eq!(convert_str(&json, Format::Json, format).unwrap(), source);
    }
    assert!(convert_str("{}", Format::Json, Format::Rust).is_err());
    assert!(convert_str(EXAMPLES[9].2, Format::Rust, Format::Python).is_err());
}

#[test]
fn syntax_errors_report_location_and_depth_is_bounded() {
    let error = parse(Format::Rust, "fn ok() {}\nfn broken( {\n").unwrap_err();
    assert_eq!(error.location().unwrap().0, 2);
    assert!(parse_max_depth(Format::Rust, EXAMPLES[9].2, 1).is_err());
    assert!(omnifile::api::parse_bytes(Format::Rust, b"\xff").is_err());
    assert!(strict_validate(Format::JavaScript, EXAMPLES[13].2).is_err());
    assert!(strict_validate(Format::C, EXAMPLES[6].2).is_err());
}

#[test]
fn rust_symbols_survive_the_reorganization() {
    let doc = parse(Format::Rust, "fn sum(a: i32, b: i32) -> i32 { a + b }\n").unwrap();
    let analysis = field(&doc, "analysis");
    let OmniValue::Array(symbols) = field(analysis, "symbols") else {
        panic!("expected symbols")
    };
    assert!(
        symbols
            .iter()
            .any(|symbol| field(symbol, "name").as_str() == Some("sum"))
    );
    assert!(matches!(field(analysis, "ast"), OmniValue::Map(_)));
}

#[test]
fn language_specific_declarations_are_extracted() {
    let extra = [
        (
            Format::Sql,
            "CREATE TABLE Metrics (id INT);",
            "Metrics",
            "Struct",
        ),
        (
            Format::Tsql,
            "CREATE TABLE [Metrics] (id INT);",
            "[Metrics]",
            "Struct",
        ),
        (
            Format::Swift,
            "struct Box { let size: Int }",
            "Box",
            "Struct",
        ),
    ];
    let fixtures = [
        (0, "main", "Function"),
        (1, "HELLO", "Module"),
        (2, "add", "Function"),
        (3, "saxpy", "Function"),
        (4, "Test", "Class"),
        (5, "message", "Variable"),
        (6, "saxpy", "Function"),
        (7, "add", "Function"),
        (8, "add", "Method"),
        (9, "sum", "Function"),
        (11, "sum", "Function"),
        (13, "User", "Interface"),
        (14, "App", "Variable"),
    ];
    for (format, source, expected, kind) in fixtures
        .into_iter()
        .map(|(index, expected, kind)| (EXAMPLES[index].0, EXAMPLES[index].2, expected, kind))
        .chain(extra)
    {
        let doc = parse(format, source).unwrap_or_else(|error| panic!("{format:?}: {error}"));
        let symbols = field(field(&doc, "analysis"), "symbols")
            .as_array()
            .unwrap();
        assert!(
            symbols.iter().any(|symbol| {
                field(symbol, "name").as_str() == Some(expected)
                    && field(symbol, "kind").as_str() == Some(kind)
            }),
            "{format:?}: missing {kind} {expected}; symbols: {symbols:?}"
        );
    }
}

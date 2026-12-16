# OmniFile API examples

## Private modules

```compile_fail,E0603
use omnifile::core;
```

## Public conversion API

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{convert_str, strict_validate, Format};

strict_validate(Format::Json, r#"{"name":"Alice"}"#)?;
let json = convert_str(r#"{"name":"Alice"}"#, Format::Json, Format::Json)?;
assert!(json.contains("Alice"));
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `analyze`

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{analyze, Format};

let report = analyze(Format::Json, r#"{"name":"Alice","age":30}"#)?;
assert!(report.valid);
assert_eq!(report.format, Format::Json);
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `parse`

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{parse, Format, OmniValue};

let value = parse(Format::Json, r#"{"name":"Alice"}"#)?;
assert!(matches!(value, OmniValue::Map(..)));
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `validate`

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{validate, Format};

validate(Format::Json, r#"{"ok":true}"#)?;
assert!(validate(Format::Json, "{").is_err());
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `render`

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{parse, render, Format};

let value = parse(Format::Json, r#"{"name":"Alice"}"#)?;
let json = render(Format::Json, &value)?;
assert!(json.contains("Alice"));
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `convert`

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{convert, Format};

let out = convert(Format::Json, Format::Json, br#"{"name":"Alice"}"#)?;
let json = String::from_utf8(out).expect("json output should be utf-8");
assert!(json.contains("Alice"));
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `parse_bytes`

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{parse_bytes, Format};

let value = parse_bytes(Format::Json, br#"{"name":"Alice"}"#)?;
assert_eq!(value.type_name(), "map");
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `format_bytes`

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{format_bytes, parse, Format};

let value = parse(Format::Json, r#"{"name":"Alice"}"#)?;
let bytes = format_bytes(Format::Json, &value)?;
let text = String::from_utf8(bytes).expect("json output should be utf-8");
assert!(text.contains("Alice"));
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `normalize`

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{normalize, Format};

let normalized = normalize(Format::Json, "{\"b\":true,\"a\":1}")?;
assert!(normalized.contains("\"a\""));
assert!(normalized.contains("\"b\""));
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `format_content`

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{format_content, Format};

let normalized = format_content(Format::Json, "{\"b\":true,\"a\":1}")?;
assert!(normalized.contains("\"a\""));
assert!(normalized.contains("\"b\""));
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `parse_reader`

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{parse_reader, Format};
use std::io::Cursor;

let mut reader = Cursor::new(br#"{"hello":"world"}"#);
let value = parse_reader(Format::Json, &mut reader)?;
assert_eq!(value.type_name(), "map");
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `write_writer`

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{parse, write_writer, Format};

let value = parse(Format::Json, r#"{"name":"Alice"}"#)?;
let mut out = Vec::new();
write_writer(Format::Json, &value, &mut out)?;

let rendered = String::from_utf8(out).expect("json output should be utf-8");
assert!(rendered.contains("Alice"));
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `write_file`

```no_run
use omnifile::api::{parse, write_file, Format};
use std::path::Path;

let value = parse(Format::Json, r#"{"name":"Alice"}"#)?;
write_file(Format::Yaml, &value, Path::new("output.yaml"))?;
# Ok::<(), omnifile::api::ConvertError>(())
```

## `describe`

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{describe, Format};

let tags = describe(Format::Json, r#"{"name":"Alice"}"#)?;
assert!(tags.iter().any(|tag| tag == "object"));
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `strict_validate`

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{strict_validate, Format};

strict_validate(Format::Json, r#"{"name":"Alice"}"#)?;
assert!(strict_validate(Format::Json, r#"{"name":"Alice","name":"Bob"}"#).is_err());
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `strict_validate_bytes`

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{strict_validate_bytes, Format};

strict_validate_bytes(Format::Json, br#"{"name":"Alice"}"#)?;
assert!(strict_validate_bytes(Format::Json, br#"{"name":"Alice","name":"Bob"}"#).is_err());
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

## `render_html_comment`

```rust
use omnifile::api::render_html_comment;

let comment = render_html_comment("generated by omnifile");
assert!(comment.contains("generated by omnifile"));
assert!(comment.contains("<!--"));
```

## `markdown_metadata`

```rust
use omnifile::api::markdown_metadata;

let md = br#"**Domains:** billing"#;
let meta = markdown_metadata(md)?.expect("metadata expected");
assert_eq!(meta.domains.as_deref(), Some("billing"));
# Ok::<(), omnifile::api::ConvertError>(())
```

## `markdown_sections`

```rust
use omnifile::api::markdown_sections;

let md = br#"## Intro
Hello

## Details
More text"#;
let sections = markdown_sections(md)?;

assert_eq!(sections.len(), 1);
assert!(sections[0].0.contains("Intro"));
# Ok::<(), omnifile::api::ConvertError>(())
```

## `markdown_text`

```rust
use omnifile::api::markdown_text;

let text = markdown_text(b"# Title\n\nHello **world**")?;
assert!(text.contains("Title"));
assert!(text.contains("world"));
# Ok::<(), omnifile::api::ConvertError>(())
```

## `validate_inline_markdown`

```rust
use omnifile::api::validate_inline_markdown;

validate_inline_markdown("**bold** and `code`")?;
# Ok::<(), omnifile::api::ConvertError>(())
```

## `render_xml_special`

```rust
use omnifile::api::render_xml_special;

let xml = render_xml_special("note", "raw <x>", "xml-stylesheet", "href=\"style.xsl\"", "hello");
assert!(xml.contains("note"));
assert!(xml.contains("<![CDATA["));
assert!(xml.contains("xml-stylesheet"));
```

## Library workflow

```rust
# #[cfg(feature = "json")]
# {
use omnifile::api::{convert_str, parse, validate, Format};

let input = r#"{"name":"omnifile","ok":true}"#;
let value = parse(Format::Json, input)?;
validate(Format::Json, input)?;
let json = convert_str(input, Format::Json, Format::Json)?;

assert!(json.contains("omnifile"));
assert_eq!(value.as_map().unwrap().len(), 2);
# }
# Ok::<(), omnifile::api::ConvertError>(())
```

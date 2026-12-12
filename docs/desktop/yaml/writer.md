# YAML — Writer

[Rust source](../../../src/desktop/yaml/writer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `yaml` Cargo feature in the standard profile. This is a native writer helper. Use the core facade when converting across formats, and check the target format’s fidelity limits.

## `YamlNode<'a>`

Node tree for writing YAML output.

```
pub enum YamlNode<'a> {
    Null,
    Scalar(&'a str),
    Sequence(Vec<YamlNode<'a>>),
    Mapping(Vec<(&'a str, YamlNode<'a>)>),
}
```

## `write_yaml`

Serializes a `YamlNode` tree into a YAML string.

```
pub fn write_yaml(node: &YamlNode<'_>) -> String
```

### Behavior

- Always starts with `---\n` document marker
- Scalars that need quoting are wrapped in double quotes
- `needs_quoting` returns `true` for: `true`, `false`, `null`, `~`, `yes`, `no`, `on`, `off` (case-insensitive), and strings containing `:`, `#`, `[`, `]`, `{`, `}`, `,`, `&`, `*`, `!`, `|`, `>`, `'`, `"`, `%`, `@`, `` ` ``
- Sequences use `- ` prefix with proper indentation
- Mappings use `key: value` format with nested indentation (2 spaces per level)

The writer supports mapping and named-list helpers. See write_yaml_map and write_yaml_document.

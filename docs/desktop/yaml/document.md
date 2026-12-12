# Owned YAML documents

Use [omnifile::api::parse_yaml_document](../../../src/core/omni/parser.rs) for owned sequences,
mappings and scalars. It returns the shared JSON document value type for easy
navigation. It rejects duplicate keys in that owned representation.

The ownership API supports the same bounded YAML subset as the parser. Empty
flow collections and inline mapping entries in block sequences are supported.
This is not a full YAML implementation: nonempty flow collections, anchors,
aliases, tags and block scalars are outside the current subset.

See [the lightweight YAML value](value.md) and [parser limits](parser.md).

The previous `yaml::document::parse` path remains available for compatibility.

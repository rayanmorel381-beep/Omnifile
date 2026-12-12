# Owned JSON documents and schema checks

Use [json::document](../../../src/desktop/json/document/mod.rs) when a native marker
value is not enough. It reads an owned tree with from_slice, from_str or
from_reader. Numbers retain their original spelling instead of being
immediately rounded to floating point. raw_member returns the original
source bytes of one top-level object member. to_vec and to_vec_pretty
serialize the owned tree.

The [schema validator](../../../src/desktop/json/schema/mod.rs) implements the JSON
Schema subset used by SciForge profiles. Compile a rule with validator_for
and run validate on a document value. Unsupported keywords and patterns
are rejected rather than ignored. Resolve schema references before
compilation; this module is not a complete JSON Schema implementation.

See [the lightweight JSON value](value.md) and [parser limits](parser.md).

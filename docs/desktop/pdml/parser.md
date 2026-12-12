# PDML (Packet Details Markup Language)

The [PDML module](../../../src/desktop/pdml/mod.rs) reads the XML format exported by packet
analysis tools. It exposes a native PdmlDocument tree with packets, protocol
nodes and fields. It is included in the standard Cargo profile under pdml but
is exposed as the Pdml variant of the shared Format enum.

Use omnifile::desktop::pdml::parse_pdml for a native tree or validate_pdml to check
structure. The core facade also re-exports PdmlLimits and DEFAULT_PDML_LIMITS
for bounded parsing. This parser does not perform packet capture or protocol
analysis.

The [PDML bridge](../../../src/desktop/pdml/parser.rs) validates PDML with the
native parser, then uses the shared XML tree representation for conversion. You can round-trip through JSON or XML when
the target representation retains the PDML root and hierarchy. Output is
validated as PDML; an arbitrary document cannot be relabeled as PDML.

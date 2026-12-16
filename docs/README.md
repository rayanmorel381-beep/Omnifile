# Omnifile documentation

Format guides link to implementation pages where there is a native parser,
writer or other substantive module. Signature checks and byte pass-through
are described in their format guide without implying a full codec.

## Code

- [Programming languages and source exchange](code/README.md)

## Desktop formats

- [CSV](desktop/csv/parser.md)
- [HTML](desktop/html/parser.md)
- [INI](desktop/ini/parser.md)
- [JSON](desktop/json/parser.md)
- [Markdown](desktop/markdown/parser.md)
- [PDF](desktop/pdf/parser.md)
- [PDML](desktop/pdml/parser.md)
- [TOML](desktop/toml/parser.md)
- [TXT](desktop/txt/README.md)
- [XML](desktop/xml/parser.md)
- [YAML](desktop/yaml/parser.md)
- [TSV](desktop/tsv/README.md)
- [XLSX](desktop/xlsx/README.md)
- [ODS](desktop/ods/README.md)
- [DOCX](desktop/docx/README.md)
- [ODT](desktop/odt/README.md)
- [ZIP packages](desktop/zip/README.md)

PDML uses its native reader through the shared conversion API.

## CAD / CAO (in active implementation)

- [STEP](cao/step/README.md)
- [IGES](cao/iges/README.md)
- [BREP](cao/brep/README.md)
- [Parasolid](cao/parasolid/README.md)
- [DXF](cao/dxf/README.md)

## 3D meshes

- [GLB](mesh/glb/README.md)
- [FBX](mesh/fbx/README.md)
- [PLY](mesh/ply/README.md)
- [OBJ](mesh/obj/README.md)
- [glTF](mesh/gltf/README.md)
- [STL](mesh/stl/README.md)
- [3MF](mesh/three_mf/README.md)

## Media

- [PNG](media/png/README.md)
- [MP4](media/mp4/README.md)
- [MP3](media/mp3/README.md)
- [WAV](media/wave/README.md)
- [FLAC](media/flac/README.md)
- [JPEG](media/jpeg/README.md)
- [WebP](media/webp/README.md)
- [TIFF](media/tiff/README.md)
- [SVG](media/svg/README.md)
- [AIFF](media/aiff/README.md)
- [Ogg container](media/ogg/README.md)
- [Ogg / Opus](media/opus/README.md)
- [M4A](media/m4a/README.md)
- [AAC](media/aac/README.md)
- [WebM](media/webm/README.md)
- [Matroska / MKV](media/mkv/README.md)
- [QuickTime / MOV](media/mov/README.md)

## MAO / music production

- [MAO implementation status](mao/README.md)
- [MAO roadmap](../ComingSoon.md#music-production-mao)

## Shared guides

The repository is not yet published as a stable release. See the root
[ComingSoon.md](../ComingSoon.md) for the current implementation status.

- [Getting started](GETTING_STARTED.md)
- [Format behavior](FORMAT_BEHAVIOR.md)
- [Format support matrix](FORMAT_SUPPORT.md)
- [Shared compression](core/compression.md)
- [Local OCR](core/ocr.md)
- [Cargo features](FEATURES.md)
- [Core API](core/api.md)
- [Browser runtime](BROWSER_RUNTIME.md)
- [Continuous integration](CI.md)

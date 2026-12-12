# OpenDocument Text (ODT)

The `odt` feature enables reading and writing ODF text documents through the
byte API. It uses the shared ZIP layer and the format’s XML readers/writers.
The supported content is paragraphs, headings and tables, not a fully styled
office document. The shared representation provides ordered blocks and a text
view; conversions retain only what the destination model can express.

~~~sh
omnifile input.odt odt json > document.json
omnifile document.json json odt > rebuilt.odt
~~~

An ODT-to-ODT conversion validates the input and copies its bytes unchanged.
Creating a new ODT does not preserve all layout, images, styles or embedded
objects. See the [native codec guide](codec.md) and [source](../../../src/desktop/odt/mod.rs).

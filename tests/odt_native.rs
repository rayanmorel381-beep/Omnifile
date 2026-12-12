#![cfg(feature = "odt")]

use omnifile::{
    api::{Format, OmniValue, format_bytes, parse_bytes, strict_validate_bytes},
    desktop::zip::{Compression, ZipArchive, write_stored_zip},
};

const MIME: &str = "application/vnd.oasis.opendocument.text";
const MANIFEST: &str = "<m:manifest xmlns:m=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\"><m:file-entry m:full-path=\"/\" m:media-type=\"application/vnd.oasis.opendocument.text\"/><m:file-entry m:full-path=\"content.xml\" m:media-type=\"text/xml\"/></m:manifest>";
const OPEN: &str = "<o:document-content xmlns:o=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:t=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" xmlns:g=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" xmlns:s=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:f=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\">";

fn get<'a>(value: &'a OmniValue, key: &str) -> &'a OmniValue {
    &value
        .as_map()
        .unwrap()
        .iter()
        .find(|(k, _)| k == key)
        .unwrap()
        .1
}

fn odt(xml: &str, mime: &str) -> Vec<u8> {
    write_stored_zip(&[
        ("mimetype", mime.as_bytes()),
        ("content.xml", xml.as_bytes()),
        ("META-INF/manifest.xml", MANIFEST.as_bytes()),
    ])
    .unwrap()
}

#[test]
fn round_trips_text_styles_and_repeated_table_cells() {
    let source = format!(
        concat!(
            "{OPEN}<o:automatic-styles>",
            "<s:style s:name=\"parent\" s:family=\"text\"><s:text-properties f:font-weight=\"bold\"/></s:style>",
            "<s:style s:name=\"run\" s:family=\"text\" s:parent-style-name=\"parent\"><s:text-properties f:font-style=\"italic\"/></s:style>",
            "</o:automatic-styles><o:body><o:text>",
            "<t:h t:outline-level=\"2\">Heading</t:h>",
            "<t:p>  A <t:span t:style-name=\"run\"> &amp; B&#xE9;</t:span><t:s t:c=\"2\"/><t:tab/>x<t:line-break/>y  </t:p>",
            "<g:table><g:table-row g:number-rows-repeated=\"2\"><g:table-cell g:number-columns-repeated=\"2\"><t:p>C</t:p></g:table-cell></g:table-row></g:table>",
            "</o:text></o:body></o:document-content>"
        ),
        OPEN = OPEN
    );
    let doc = parse_bytes(Format::Odt, &odt(&source, MIME)).unwrap();
    assert_eq!(
        get(&doc, "text").as_str(),
        Some("Heading\nA & Bé  \tx\ny\nC\tC\nC\tC")
    );
    let blocks = get(&doc, "blocks").as_array().unwrap();
    assert_eq!(get(&blocks[0], "level").as_integer(), Some(2));
    let runs = get(&blocks[1], "spans").as_array().unwrap();
    assert_eq!(get(&runs[1], "bold").as_bool(), Some(true));
    assert_eq!(get(&runs[1], "italic").as_bool(), Some(true));
    let result = format_bytes(Format::Odt, &doc).unwrap();
    let package = ZipArchive::open(&result).unwrap();
    assert_eq!(package.entries()[0].name, "mimetype");
    assert_eq!(package.entries()[0].compression, Compression::Stored);
    assert_eq!(
        get(&parse_bytes(Format::Odt, &result).unwrap(), "text"),
        get(&doc, "text")
    );
    strict_validate_bytes(Format::Odt, &result).unwrap();
}

#[test]
fn rejects_other_mimetypes_bombs_and_xml_doctype() {
    let body =
        format!("{OPEN}<o:body><o:text><t:p>Hi</t:p></o:text></o:body></o:document-content>");
    assert!(
        parse_bytes(
            Format::Odt,
            &odt(&body, "application/vnd.oasis.opendocument.spreadsheet")
        )
        .is_err()
    );
    let bomb = body.replace("Hi", "<t:s t:c=\"9000000\"/>");
    assert!(parse_bytes(Format::Odt, &odt(&bomb, MIME)).is_err());
    let doctype = format!("<!DOCTYPE x>{body}");
    assert!(parse_bytes(Format::Odt, &odt(&doctype, MIME)).is_err());
}

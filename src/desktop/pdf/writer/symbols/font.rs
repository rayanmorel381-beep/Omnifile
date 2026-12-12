use std::fmt::Write;

use super::super::text::push_object;

const GLYPHS: &[(char, &str, &str)] = &[
    (
        '→',
        "right",
        "85 300 m 520 300 l 360 460 m 520 300 l 360 140 l S",
    ),
    (
        '←',
        "left",
        "515 300 m 80 300 l 240 460 m 80 300 l 240 140 l S",
    ),
    (
        '↑',
        "up",
        "300 80 m 300 630 l 140 470 m 300 630 l 460 470 l S",
    ),
    (
        '↓',
        "down",
        "300 630 m 300 80 l 140 240 m 300 80 l 460 240 l S",
    ),
    (
        '↔',
        "leftRight",
        "80 300 m 520 300 l 240 460 m 80 300 l 240 140 l 360 460 m 520 300 l 360 140 l S",
    ),
    ('✓', "check", "80 285 m 230 130 l 530 550 l S"),
    (
        '✔',
        "heavyCheck",
        "90 295 m 230 155 l 510 545 l 570 500 l 240 30 l 35 235 l h f",
    ),
    ('✗', "cross", "115 120 m 490 525 l 115 525 m 490 120 l S"),
    ('─', "horizontal", "0 300 m 600 300 l S"),
    ('│', "vertical", "300 -340 m 300 940 l S"),
    ('├', "branch", "300 -340 m 300 940 l 300 300 m 600 300 l S"),
    ('└', "lowerLeft", "300 940 m 300 300 l 600 300 l S"),
    ('┌', "upperLeft", "300 -340 m 300 300 l 600 300 l S"),
    (
        '┤',
        "branchLeft",
        "300 -340 m 300 940 l 0 300 m 300 300 l S",
    ),
    ('┘', "lowerRight", "300 940 m 300 300 l 0 300 l S"),
    ('┐', "upperRight", "300 -340 m 300 300 l 0 300 l S"),
    (
        '┬',
        "branchDown",
        "0 300 m 600 300 l 300 300 m 300 -340 l S",
    ),
    ('┴', "branchUp", "0 300 m 600 300 l 300 300 m 300 940 l S"),
    (
        '┼',
        "intersection",
        "0 300 m 600 300 l 300 -340 m 300 940 l S",
    ),
];

pub(in crate::desktop::pdf) const OBJECTS: usize = GLYPHS.len() + 3;

pub(in crate::desktop::pdf) fn code(ch: char) -> Option<u8> {
    GLYPHS
        .iter()
        .position(|&(symbol, _, _)| symbol == ch)
        .map(|i| (i + 1) as u8)
}

pub(in crate::desktop::pdf) fn write(pdf: &mut String, offsets: &mut Vec<usize>) {
    let count = GLYPHS.len();
    let font_id = offsets.len() + 1;
    let mut procs = String::new();
    let mut encoding = String::new();
    for (i, &(_, name, _)) in GLYPHS.iter().enumerate() {
        write!(procs, "/{name} {} 0 R ", font_id + 2 + i).unwrap();
        write!(encoding, "/{name} ").unwrap();
    }
    let widths = "600 ".repeat(count);
    let cmap_id = font_id + count + 2;
    push_object(
        pdf,
        offsets,
        &format!(
            "<< /Type /Font /Subtype /Type3 /Name /OmniSymbols
           /FontBBox [-36 -376 636 976] /FontMatrix [0.001 0 0 0.001 0 0]
           /CharProcs << /.notdef {} 0 R {procs} >>
           /Encoding << /Type /Encoding /Differences [0 /.notdef {encoding}] >>
           /FirstChar 1 /LastChar {count} /Widths [{widths}] /Resources << >>
           /ToUnicode {cmap_id} 0 R >>",
            font_id + 1
        ),
    );
    push_stream(pdf, offsets, "600 0 -36 -376 636 976 d1\n");
    for &(_, _, shape) in GLYPHS {
        push_stream(
            pdf,
            offsets,
            &format!("600 0 -36 -376 636 976 d1\n52 w 0 J 1 j\n{shape}\n"),
        );
    }
    let mut cmap = String::from(
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
        /CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n\
        /CMapName /OmniSymbolsUnicode def\n/CMapType 2 def\n\
        1 begincodespacerange\n<00> <FF>\nendcodespacerange\n",
    );
    writeln!(cmap, "{count} beginbfchar").unwrap();
    for (i, &(symbol, _, _)) in GLYPHS.iter().enumerate() {
        writeln!(cmap, "<{:02X}> <{:04X}>", i + 1, symbol as u32).unwrap();
    }
    cmap.push_str("endbfchar\nendcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");
    push_stream(pdf, offsets, &cmap);
}

pub(super) fn push_stream(pdf: &mut String, offsets: &mut Vec<usize>, text: &str) {
    push_object(
        pdf,
        offsets,
        &format!("<< /Length {} >>\nstream\n{text}endstream", text.len()),
    );
}

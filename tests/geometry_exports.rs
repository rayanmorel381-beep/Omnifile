#![cfg(all(
    feature = "obj",
    feature = "dxf",
    feature = "stl",
    feature = "json",
    feature = "csv",
    feature = "tsv"
))]

use omnifile::api::{Format, OmniValue, convert, parse_bytes};
use omnifile::desktop::json::document::{self, Value};

const TWO_MESHES: &[u8] = b"v 1.25 0 0\nv 0 1 0\nv 0 0 1\nv 8 8 8\n\
    o First\nf 1 2 3\ng Second\nf -2 -3 -4\n";

#[test]
fn obj_exports_two_meshes_and_the_unused_point() {
    let json = convert(Format::Obj, Format::Json, TWO_MESHES).unwrap();
    let doc: Value = document::from_slice(&json).unwrap();
    assert_eq!(doc["unit"], "unspecified");
    let parts = doc["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[0]["name"], "First");
    assert_eq!(parts[1]["name"], "Second");
    assert_eq!(parts[0]["mesh"]["topology"], "triangles");
    assert_eq!(parts[2]["mesh"]["topology"], "points");
    assert_eq!(parts[0]["mesh"]["indices"].as_array().unwrap().len(), 3);
    assert_eq!(parts[0]["mesh"]["vertices"][0]["position"][0], 1.25);
    let csv = convert(Format::Obj, Format::Csv, TWO_MESHES).unwrap();
    let table = parse_bytes(Format::Csv, &csv).unwrap();
    let (headers, rows) = table.as_table().unwrap();
    assert_eq!(
        headers,
        [
            "mesh_id",
            "mesh_name",
            "vertex_index",
            "x",
            "y",
            "z",
            "unit"
        ]
    );
    assert_eq!(rows.len(), 7);
    assert_eq!(rows[0][1].as_str(), Some("First"));
    assert_eq!(rows[3][1].as_str(), Some("Second"));
    assert_eq!(rows[6][3].as_str(), Some("8"));
}

#[test]
fn dxf_lines_and_stl_facets_keep_distinct_shapes() {
    let dxf = b"0\nSECTION\n2\nENTITIES\n0\nLINE\n8\nLayer0\n10\n1\n20\n2\n11\n3\n21\n4\n0\nENDSEC\n0\nEOF\n";
    let json = convert(Format::Dxf, Format::Json, dxf).unwrap();
    let doc: Value = document::from_slice(&json).unwrap();
    assert_eq!(doc["parts"][0]["mesh"]["topology"], "lines");
    let points = convert(Format::Dxf, Format::Tsv, dxf).unwrap();
    let table = parse_bytes(Format::Tsv, &points).unwrap();
    let (_, rows) = table.as_table().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1][5], OmniValue::String("0".into()));

    let stl = b"solid s\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid s\n";
    let points = convert(Format::Stl, Format::Csv, stl).unwrap();
    let table = parse_bytes(Format::Csv, &points).unwrap();
    assert_eq!(table.as_table().unwrap().1.len(), 3);
    let json = convert(Format::Stl, Format::Json, stl).unwrap();
    let native: Value = document::from_slice(&json).unwrap();
    assert_eq!(native["triangles"].as_array().unwrap().len(), 1);
}

#[test]
fn raw_container_is_not_exposed_as_decoded_geometry() {
    let header = [b'g', b'l', b'T', b'F', 2, 0, 0, 0, 12, 0, 0, 0];
    assert!(convert(Format::Glb, Format::Csv, &header).is_err());
    assert!(convert(Format::Obj, Format::Json, b"v NaN 0 0").is_err());
}

#[cfg(feature = "step")]
#[test]
fn step_straight_edge_uses_vertices_not_the_line_direction() {
    use omnifile::{api::MeshTopology, cao::step};
    let raw = b"ISO-10303-21;\nDATA;\n#1=CARTESIAN_POINT('',(1.,2.,3.));\n#2=CARTESIAN_POINT('',(4.,5.,6.));\n#3=VERTEX_POINT('',#1);\n#4=VERTEX_POINT('',#2);\n#5=LINE('',#1,#88);\n#6=EDGE_CURVE('',#3,#4,#5,.T.);\nENDSEC;\nEND-ISO-10303-21;";
    let doc = step::read(raw).unwrap();
    let m = doc
        .geometry()
        .parts
        .iter()
        .filter_map(|p| p.mesh.as_ref())
        .find(|m| m.topology == MeshTopology::Lines)
        .unwrap();
    assert_eq!(m.indices, [0, 1]);
    assert_eq!(m.vertices[0].position, [1.0, 2.0, 3.0]);
    assert_eq!(m.vertices[1].position, [4.0, 5.0, 6.0]);
    assert_eq!(step::write(&doc).unwrap(), raw);
}

#[cfg(feature = "iges")]
#[test]
fn iges_preserves_bytes_and_decodes_parameter_records() {
    use omnifile::{api::MeshTopology, cao::iges};
    let raw = format!(
        "{:<72}S0000001\n{:<72}D0000001\n{:<72}D0000002\n{:<72}D0000003\n{:<72}D0000004\n{:<64}{:>8}P0000001\n{:<64}{:>8}P0000002\n{:<72}T0000001\n",
        "",
        format!("{:>8}", 116),
        "",
        format!("{:>8}", 110),
        "",
        "116,1.25,2.5,3.75,0;",
        1,
        "110,1,2,3,4,5,6;",
        3,
        ""
    );
    let doc = iges::read(raw.as_bytes()).unwrap();
    let parts = &doc.geometry().parts;
    let points = parts[0].mesh.as_ref().unwrap();
    let lines = parts[1].mesh.as_ref().unwrap();
    assert_eq!(points.topology, MeshTopology::Points);
    assert_eq!(points.vertices[0].position, [1.25, 2.5, 3.75]);
    assert_eq!(lines.topology, MeshTopology::Lines);
    assert_eq!(lines.vertices[1].position, [4.0, 5.0, 6.0]);
    assert_eq!(iges::write(&doc).unwrap(), raw.as_bytes());
}

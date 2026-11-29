#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn insert_explodes_block_members_with_the_placement_transform() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    // Block-local member line (0,0)-(1,0).
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(2),
                type_key: "test".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(2),
            layer: LayerId(0),
            space: SpaceId::Block(BlockId(1)),
            geometry: SemanticGeometry::Line {
                start: p(0.0, 0.0, 0.0),
                end: p(1.0, 0.0, 0.0),
            },
            draw_order: 0,
        })
        .unwrap();
    // Model INSERT at (10, 0) with the identity rotation/scale.
    let mut transform = Transform3::identity();
    transform.matrix[0][3] = 10.0;
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "test".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Insert {
                block: BlockId(1),
                transform,
                attributes: Vec::new(),
            },
            draw_order: 0,
        })
        .unwrap();
    let db = builder.finish().unwrap();

    let (bytes, report) = export_db(&db);
    let entities = read_entities(&bytes);
    assert_eq!(entities.len(), 1);
    match &entities[0] {
        EntityType::Line(line) => {
            assert_eq!(line.start, Vector3::new(10.0, 0.0, 0.0));
            assert_eq!(line.end, Vector3::new(11.0, 0.0, 0.0));
        }
        other => panic!("expected exploded LINE, got {other:?}"),
    }
    assert!(report
        .entries
        .iter()
        .any(|e| e.code == "export.converted.insert"));
    // The block is referenced, so it is not reported as unreferenced.
    assert!(!report
        .entries
        .iter()
        .any(|e| e.code == "export.dropped.unreferenced_block"));
}
#[test]
pub(crate) fn unsupported_kinds_are_dropped_with_stable_codes() {
    let cases: Vec<(&str, SemanticGeometry)> = vec![
        (
            "shape",
            SemanticGeometry::Shape {
                shape_name: "test".into(),
                code: 1,
                position: p(0.0, 0.0, 0.0),
                size: 1.0,
                rotation: 0.0,
                font: None,
            },
        ),
        (
            "image",
            SemanticGeometry::Image {
                origin: p(0.0, 0.0, 0.0),
                u: p(1.0, 0.0, 0.0),
                v: p(0.0, 1.0, 0.0),
                pixels: [1.0, 1.0],
                file: None,
                clip: None,
                visible: true,
                adjust: ImageAdjust::default(),
            },
        ),
        (
            "mask",
            SemanticGeometry::Mask {
                boundary: vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(1.0, 1.0, 0.0)],
                inverted: false,
            },
        ),
        (
            "opaque",
            SemanticGeometry::Opaque {
                type_key: "ACAD_PROXY_ENTITY".into(),
                version: 1,
                payload: Vec::new(),
            },
        ),
    ];
    for (kind, geometry) in cases {
        let (bytes, report) = export_one(geometry);
        assert!(
            read_entities(&bytes).is_empty(),
            "{kind} must not be emitted"
        );
        assert_eq!(report.counts.dropped, 1, "{kind}");
        assert!(
            report
                .entries
                .iter()
                .any(|e| e.code == format!("export.dropped.{kind}")),
            "{kind}: {:?}",
            report.entries
        );
        assert_ne!(report.completeness, Completeness::Complete, "{kind}");
    }
}
/// Raster images are **not exported** (they reference an external resource), so
/// the export cannot write the display transfer either. The report must say so
/// honestly — naming brightness/contrast/fade and the monochrome flag — instead
/// of dropping the row silently. Tests the current boundary; it is not a claim
/// that IMAGEADJUST values are written to DXF/DWG.
#[test]
pub(crate) fn dropped_image_reports_its_unexported_display_transfer() {
    let adjust = ImageAdjust {
        brightness: 30,
        contrast: 70,
        fade: 20,
        monochrome: true,
    };
    let (bytes, report) = export_one(SemanticGeometry::Image {
        origin: p(0.0, 0.0, 0.0),
        u: p(1.0, 0.0, 0.0),
        v: p(0.0, 1.0, 0.0),
        pixels: [8.0, 8.0],
        file: Some("textures/logo.png".into()),
        clip: None,
        visible: true,
        adjust,
    });
    assert!(read_entities(&bytes).is_empty(), "no entity is emitted");
    assert_eq!(report.counts.dropped, 1);
    let messages: Vec<&str> = report
        .entries
        .iter()
        .filter(|entry| entry.code == "export.dropped.image")
        .map(|entry| entry.message.as_str())
        .collect();
    assert_eq!(messages.len(), 2, "one drop record per declared reason");
    let joined = messages.join(" | ");
    for needle in [
        "external resource",
        "brightness 30",
        "contrast 70",
        "fade 20",
        "monochrome true",
    ] {
        assert!(
            joined.contains(needle),
            "{needle:?} missing from {joined:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// 2. OCS round-trip: export(import(x)) == x.
// ---------------------------------------------------------------------------
/// Build a source acadrust document with a tilted circle and a bulge polyline,
/// import it, export it, import the export, and compare the geometry.
#[test]
pub(crate) fn tilted_circle_and_bulge_polyline_round_trip_through_ocs() {
    let mut source = CadDocument::new();
    let mut circle = acadrust::entities::Circle::from_coords(3.0, 4.0, 5.0, 2.0);
    let tilted = Vector3::new(1.0, 1.0, 1.0).normalize();
    circle.normal = tilted;
    source.add_entity(EntityType::Circle(circle)).unwrap();

    let mut poly = acadrust::entities::LwPolyline::new();
    poly.elevation = 1.5;
    poly.add_vertex(acadrust::entities::LwVertex {
        location: acadrust::Vector2::new(0.0, 0.0),
        bulge: 0.0,
        start_width: 0.0,
        end_width: 0.0,
        vertex_id: 0,
    });
    poly.add_vertex(acadrust::entities::LwVertex {
        location: acadrust::Vector2::new(4.0, 0.0),
        bulge: 0.75,
        start_width: 0.0,
        end_width: 0.0,
        vertex_id: 0,
    });
    poly.add_vertex(acadrust::entities::LwVertex {
        location: acadrust::Vector2::new(4.0, 3.0),
        bulge: 0.0,
        start_width: 0.0,
        end_width: 0.0,
        vertex_id: 0,
    });
    source.add_entity(EntityType::LwPolyline(poly)).unwrap();

    let source_bytes = DxfWriter::new(&source).write_to_vec().unwrap();
    let imported = import_bytes(&source_bytes);
    let (exported_bytes, report) = export_db(&imported);
    let reimported = import_bytes(&exported_bytes);

    // Compare the geometry the importer resolves for each pass.
    let first: Vec<&SemanticGeometry> = imported.entities().map(|e| &e.geometry).collect();
    let second: Vec<&SemanticGeometry> = reimported.entities().map(|e| &e.geometry).collect();
    assert_eq!(first.len(), second.len(), "entity count changed");
    for (a, b) in first.iter().zip(second.iter()) {
        match (a, b) {
            (
                SemanticGeometry::Circle {
                    center: ca,
                    normal: na,
                    radius: ra,
                },
                SemanticGeometry::Circle {
                    center: cb,
                    normal: nb,
                    radius: rb,
                },
            ) => {
                assert_point(*ca, *cb);
                assert_point(*na, *nb);
                assert!((ra - rb).abs() < 1e-9);
            }
            (
                SemanticGeometry::Polyline {
                    points: pa,
                    bulges: ba,
                    closed: closed_a,
                    ..
                },
                SemanticGeometry::Polyline {
                    points: pb,
                    bulges: bb,
                    closed: closed_b,
                    ..
                },
            ) => {
                assert_eq!(closed_a, closed_b);
                assert_eq!(pa.len(), pb.len());
                for (x, y) in pa.iter().zip(pb.iter()) {
                    assert_point(*x, *y);
                }
                assert_eq!(ba.len(), bb.len());
                for (x, y) in ba.iter().zip(bb.iter()) {
                    assert!((x - y).abs() < 1e-9);
                }
            }
            other => panic!("kind changed across the round trip: {other:?}"),
        }
    }
    // Both source kinds are exact.
    assert_eq!(report.counts.dropped, 0);
    assert_eq!(report.counts.converted, 0);
}

// ---------------------------------------------------------------------------
// 2. ACIS solids are tessellated at import: export must name the conversion.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn an_imported_planar_acis_solid_exports_as_a_rebuilt_3dsolid_payload() {
    use acadrust::io::dwg::dwg_writer::DwgWriter;

    let sat = include_str!("../../../../../../fixtures/acis/cube.sat");
    let mut doc = CadDocument::new();
    doc.add_entity(EntityType::Solid3D(acadrust::entities::Solid3D::from_sat(
        sat,
    )))
    .unwrap();
    let dwg = DwgWriter::write_to_vec(&doc).unwrap();

    let db = import_bytes(&dwg);
    assert!(
        db.entities()
            .any(|entity| matches!(entity.geometry, SemanticGeometry::Body3d(_))),
        "the importer must have lifted the 3DSOLID into a body"
    );

    let (bytes, report) = export_db(&db);
    let entities = read_entities(&bytes);
    let solids: Vec<&acadrust::entities::Solid3D> = entities
        .iter()
        .filter_map(|entity| match entity {
            EntityType::Solid3D(solid) => Some(solid),
            _ => None,
        })
        .collect();
    assert_eq!(
        solids.len(),
        1,
        "a planar imported solid is rebuilt as an ACIS SAT text 3DSOLID"
    );
    assert!(
        solids[0].acis_data.has_data(),
        "the 3DSOLID carries a non-empty payload"
    );
    assert!(
        solids[0].acis_data.parse().is_some(),
        "the rebuilt payload parses back as SAT"
    );
    assert!(
        !entities
            .iter()
            .any(|entity| matches!(entity, EntityType::PolyfaceMesh(_))),
        "the exact record replaces the display cache, it is not written twice"
    );
    assert_eq!(
        report.counts.exact, 0,
        "the payload is rebuilt from the lifted B-Rep, so nothing is reported exact"
    );

    let messages: Vec<&str> = report
        .entries
        .iter()
        .filter(|entry| entry.code == "export.converted.acis_solid")
        .map(|entry| entry.message.as_str())
        .collect();
    assert!(
        !messages.is_empty(),
        "the 3DSOLID conversion is recorded by name"
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("rebuilt from the retained exact B-Rep")),
        "the conversion must state that the original byte stream is not retained: {messages:?}"
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("no third-party CAD reader was used to verify")),
        "the conversion must not imply vendor verification: {messages:?}"
    );
}
#[test]
pub(crate) fn constant_width_polyline_writes_group_43_and_round_trips() {
    let (bytes, report) = export_one(SemanticGeometry::Polyline {
        points: vec![p(0.0, 0.0, 0.0), p(5.0, 0.0, 0.0)],
        bulges: vec![0.0, 0.0],
        closed: false,
        width: 1.75,
    });
    match &read_entities(&bytes)[0] {
        EntityType::LwPolyline(poly) => {
            assert!(
                (poly.constant_width - 1.75).abs() < 1e-12,
                "DXF group 43 carries the uniform width"
            );
            assert!(
                poly.vertices
                    .iter()
                    .all(|vertex| vertex.start_width == 0.0 && vertex.end_width == 0.0),
                "per-vertex taper is never invented"
            );
        }
        other => panic!("expected LWPOLYLINE, got {other:?}"),
    }
    assert_eq!(report.counts.exact, 1);
    assert_eq!(report.completeness, Completeness::Complete);

    // Writer + our reader: the constant width survives the round trip.
    let imported = import_bytes(&bytes);
    let geometry = imported
        .entities()
        .next()
        .map(|entity| &entity.geometry)
        .expect("one imported entity");
    match geometry {
        SemanticGeometry::Polyline { width, .. } => assert!((width - 1.75).abs() < 1e-12),
        other => panic!("expected a polyline, got {other:?}"),
    }
}

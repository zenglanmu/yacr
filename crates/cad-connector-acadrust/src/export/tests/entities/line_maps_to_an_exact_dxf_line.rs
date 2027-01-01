#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn line_maps_to_an_exact_dxf_line() {
    let (bytes, report) = export_one(SemanticGeometry::Line {
        start: p(0.0, 0.0, 0.0),
        end: p(10.0, 5.0, 0.0),
    });
    let entities = read_entities(&bytes);
    assert_eq!(entities.len(), 1);
    match &entities[0] {
        EntityType::Line(line) => {
            assert_eq!(line.start, Vector3::new(0.0, 0.0, 0.0));
            assert_eq!(line.end, Vector3::new(10.0, 5.0, 0.0));
        }
        other => panic!("expected LINE, got {other:?}"),
    }
    assert_eq!(report.counts.exact, 1);
    assert_eq!(report.completeness, Completeness::Complete);
}
#[test]
pub(crate) fn z_constant_polyline_keeps_bulges_as_an_exact_lwpolyline() {
    let (bytes, report) = export_one(SemanticGeometry::Polyline {
        points: vec![p(0.0, 0.0, 2.0), p(5.0, 0.0, 2.0), p(5.0, 5.0, 2.0)],
        bulges: vec![0.0, 0.5, 0.0],
        closed: false,
        width: 0.0,
    });
    match &read_entities(&bytes)[0] {
        EntityType::LwPolyline(poly) => {
            assert!((poly.elevation - 2.0).abs() < 1e-9);
            assert_eq!(poly.vertices.len(), 3);
            assert!((poly.vertices[1].bulge - 0.5).abs() < 1e-12);
        }
        other => panic!("expected LWPOLYLINE, got {other:?}"),
    }
    assert_eq!(report.counts.exact, 1);
}
#[test]
pub(crate) fn non_planar_polyline_maps_to_polyline3d_and_drops_bulges_explicitly() {
    let (bytes, report) = export_one(SemanticGeometry::Polyline {
        points: vec![p(0.0, 0.0, 0.0), p(5.0, 0.0, 3.0), p(5.0, 5.0, 6.0)],
        bulges: vec![0.0, 0.5, 0.0],
        closed: false,
        width: 0.0,
    });
    match &read_entities(&bytes)[0] {
        EntityType::Polyline3D(poly) => assert_eq!(poly.vertices.len(), 3),
        other => panic!("expected POLYLINE3D, got {other:?}"),
    }
    assert_eq!(report.counts.converted, 1);
    assert!(report
        .entries
        .iter()
        .any(|e| e.code == "export.converted.polyline_bulge"));
}
#[test]
pub(crate) fn arc_and_ellipse_and_point_map_exactly() {
    let (bytes, report) = export_one(SemanticGeometry::Arc {
        center: p(1.0, 2.0, 0.0),
        normal: p(0.0, 0.0, 1.0),
        radius: 4.0,
        start: 0.25,
        sweep: 1.0,
    });
    match &read_entities(&bytes)[0] {
        EntityType::Arc(arc) => {
            assert!((arc.radius - 4.0).abs() < 1e-12);
            assert!((arc.start_angle - 0.25).abs() < 1e-12);
            assert!((arc.end_angle - 1.25).abs() < 1e-12);
        }
        other => panic!("expected ARC, got {other:?}"),
    }
    assert_eq!(report.counts.exact, 1);

    let (bytes, _) = export_one(SemanticGeometry::Ellipse {
        center: p(0.0, 0.0, 0.0),
        normal: p(0.0, 0.0, 1.0),
        major_axis: p(3.0, 0.0, 0.0),
        ratio: 0.5,
        start: 0.0,
        sweep: std::f64::consts::TAU,
    });
    assert!(matches!(&read_entities(&bytes)[0], EntityType::Ellipse(_)));

    let (bytes, _) = export_one(SemanticGeometry::Point(p(7.0, 8.0, 9.0)));
    match &read_entities(&bytes)[0] {
        EntityType::Point(point) => assert_eq!(point.location, Vector3::new(7.0, 8.0, 9.0)),
        other => panic!("expected POINT, got {other:?}"),
    }
}
#[test]
pub(crate) fn negative_sweep_arc_round_trips_to_the_same_point_set() {
    let start = 1.0_f64;
    let sweep = -0.5_f64;
    let (bytes, report) = export_one(SemanticGeometry::Arc {
        center: p(2.0, 3.0, 0.0),
        normal: p(0.0, 0.0, 1.0),
        radius: 4.0,
        start,
        sweep,
    });
    let tau = std::f64::consts::TAU;
    let entities = read_entities(&bytes);
    let arc = match &entities[0] {
        EntityType::Arc(arc) => arc,
        other => panic!("expected ARC, got {other:?}"),
    };
    // Still an exact mapping, not a silently-mirrored complement.
    assert_eq!(report.counts.exact, 1);
    // A DXF ARC is a CCW point set, so a negative sweep exports with the angles
    // swapped: from `start + sweep` CCW to `start`.
    assert!((arc.start_angle - (start + sweep).rem_euclid(tau)).abs() < 1e-9);
    assert!((arc.end_angle - start.rem_euclid(tau)).abs() < 1e-9);
    let span = (arc.end_angle - arc.start_angle).rem_euclid(tau);
    assert!((span - sweep.abs()).abs() < 1e-9, "span {span}");

    // The exported arc's endpoints are the original arc's endpoints, swapped.
    let point_at = |angle: f64| Vector3::new(2.0 + 4.0 * angle.cos(), 3.0 + 4.0 * angle.sin(), 0.0);
    let approx = |a: Vector3, b: Vector3| (a - b).length() < 1e-9;
    assert!(approx(point_at(arc.start_angle), point_at(start + sweep)));
    assert!(approx(point_at(arc.end_angle), point_at(start)));
}
#[test]
pub(crate) fn mesh_maps_to_a_polyface_mesh_and_reports_the_drop() {
    let mesh = Mesh {
        vertices: vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0)],
        triangles: vec![[0, 1, 2]],
        normals: vec![p(0.0, 0.0, 1.0); 3],
        face_sources: Vec::new(),
        colors: vec![[255, 0, 0]; 3],
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    };
    let (bytes, report) = export_one(SemanticGeometry::Mesh(mesh));
    match &read_entities(&bytes)[0] {
        EntityType::PolyfaceMesh(poly) => {
            assert_eq!(poly.vertices.len(), 3);
            assert_eq!(poly.faces.len(), 1);
        }
        other => panic!("expected POLYFACEMESH, got {other:?}"),
    }
    assert_eq!(report.counts.converted, 1);
    assert!(report
        .entries
        .iter()
        .any(|e| e.code == "export.converted.mesh"));
}
#[test]
pub(crate) fn single_line_text_is_exact_and_newline_text_becomes_mtext() {
    let (bytes, report) = export_one(SemanticGeometry::Text {
        text: "HELLO".into(),
        position: p(1.0, 2.0, 0.0),
        style: StyleId(0),
        height: 2.5,
        rotation: 0.0,
        font: None,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    });
    assert!(matches!(&read_entities(&bytes)[0], EntityType::Text(_)));
    assert_eq!(report.counts.exact, 1);

    let (bytes, report) = export_one(SemanticGeometry::Text {
        text: "LINE1\nLINE2".into(),
        position: p(1.0, 2.0, 0.0),
        style: StyleId(0),
        height: 2.5,
        rotation: 0.0,
        font: None,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    });
    assert!(matches!(&read_entities(&bytes)[0], EntityType::MText(_)));
    assert_eq!(report.counts.converted, 1);
    assert!(report
        .entries
        .iter()
        .any(|e| e.code == "export.converted.text_mtext"));
}
#[test]
pub(crate) fn single_line_text_writes_the_width_factor_group_41() {
    let (bytes, report) = export_one(SemanticGeometry::Text {
        text: "HELLO".into(),
        position: p(1.0, 2.0, 0.0),
        style: StyleId(0),
        height: 2.5,
        rotation: 0.0,
        font: None,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: None,
        width_factor: 2.5,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    });
    assert_eq!(report.counts.exact, 1);
    match &read_entities(&bytes)[0] {
        EntityType::Text(text) => {
            assert_eq!(
                text.width_factor, 2.5,
                "the stored factor is written back as DXF group 41"
            );
        }
        other => panic!("expected TEXT, got {other:?}"),
    }
    // The internal round trip reads the same factor back.
    let reimported = import_bytes(&bytes);
    let factor = reimported
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { width_factor, .. } => Some(*width_factor),
            _ => None,
        })
        .expect("text reimports");
    assert_eq!(factor, 2.5);
}
/// Export one `Text` geometry under an explicit source `type_key`.
///
/// The DXF branch must follow the entity type key, so these cases cannot use
/// `export_one`: every entity produced by `db_with` carries the synthetic
/// `"test"` type key.
pub(crate) fn export_text_as(
    type_key: &str,
    text: &str,
    wrap_width: Option<f64>,
) -> (Vec<u8>, ExportReport) {
    export_one_as(
        type_key,
        SemanticGeometry::Text {
            text: text.into(),
            position: p(1.0, 2.0, 0.0),
            style: StyleId(0),
            height: 2.5,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Left,
            // Top folds to an MTEXT attachment without a lossy reason, so a
            // type-key MTEXT stays `Exact`; baseline would report one.
            v_align: TextAlignV::Top,
            wrap_width,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
    )
}
/// Export one geometry whose stored source class name is `type_key`.
///
/// Mirrors what the importer records: the class name survives in
/// `DbObject::type_key` even when the geometry is a reduced semantic form.
pub(crate) fn export_one_as(type_key: &str, geometry: SemanticGeometry) -> (Vec<u8>, ExportReport) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: type_key.into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry,
            draw_order: 0,
        })
        .unwrap();
    export_db(&builder.finish().unwrap())
}
#[test]
pub(crate) fn a_construct_line_without_a_construct_record_stays_a_line_and_names_the_loss() {
    // An old archive (or a copy path that did not carry the record) stores an
    // infinite XLINE/RAY as a finite `Line` clipped to the drawing extents while
    // keeping the source class name. Writing that as a DXF LINE is a real
    // approximation, so it must never be reported `Exact`; the stable code names
    // the missing construct type.
    for (type_key, code) in [
        ("AcDbXline", "export.xline_not_written"),
        ("AcDbRay", "export.ray_not_written"),
    ] {
        let (bytes, report) = export_one_as(
            type_key,
            SemanticGeometry::Line {
                start: p(-10.0, 0.0, 0.0),
                end: p(10.0, 0.0, 0.0),
            },
        );
        match &read_entities(&bytes)[0] {
            EntityType::Line(line) => {
                assert_eq!(line.start, Vector3::new(-10.0, 0.0, 0.0));
                assert_eq!(line.end, Vector3::new(10.0, 0.0, 0.0));
            }
            other => panic!("expected LINE, got {other:?}"),
        }
        assert_eq!(report.counts.exact, 0, "{type_key}");
        assert_eq!(report.counts.converted, 1, "{type_key}");
        assert_eq!(report.counts.dropped, 0, "{type_key}");
        let entry = report
            .entries
            .iter()
            .find(|e| e.code == code)
            .unwrap_or_else(|| {
                panic!(
                    "{type_key} must record the named {code} conversion: {:?}",
                    report.entries
                )
            });
        assert!(entry.message.contains(type_key), "{}", entry.message);
        assert!(
            entry.message.contains("no retained construct record"),
            "{}",
            entry.message
        );
        assert_eq!(
            report.completeness,
            Completeness::Partial(vec![entry.message.clone()]),
            "{type_key}"
        );
    }
}

/// A database with one `AcDbXline`/`AcDbRay` element whose display row is the
/// finite segment and whose retained construct record is `record`.
fn db_with_construct(type_key: &str, record: ConstructLine) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: type_key.into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Line {
                start: p(-10.0, 0.0, 0.0),
                end: p(10.0, 0.0, 0.0),
            },
            draw_order: 0,
        })
        .unwrap();
    builder
        .set_entity_construct_line(EntityId(1), record)
        .unwrap();
    builder.finish().unwrap()
}

/// Read exported bytes back with the reader for the target container.
fn read_exported(bytes: &[u8], format: ExportFormat) -> CadDocument {
    match format {
        ExportFormat::DxfText => DxfReader::from_reader(Cursor::new(bytes.to_vec()))
            .expect("the written DXF parses")
            .read()
            .expect("the written DXF reads"),
        ExportFormat::Dwg => DwgReader::from_stream(Cursor::new(bytes.to_vec()))
            .read()
            .expect("acadrust reads back its own DWG output"),
    }
}

#[test]
pub(crate) fn a_construct_record_writes_a_real_xline_and_ray_in_dxf_and_dwg() {
    let cases = [
        (
            "AcDbXline",
            ConstructLine::from_base_direction(p(1.0, 2.0, 3.0), p(1.0, 1.0, 0.0), false).unwrap(),
        ),
        (
            "AcDbRay",
            ConstructLine::from_base_direction(p(3.0, 4.0, 0.0), p(0.0, 1.0, 0.0), true).unwrap(),
        ),
    ];
    for (type_key, record) in cases {
        for format in [ExportFormat::DxfText, ExportFormat::Dwg] {
            let db = db_with_construct(type_key, record.clone());
            let (bytes, report) = export_db_format(&db, format);
            assert_eq!(report.counts.exact, 1, "{type_key} {format:?}");
            assert_eq!(report.counts.converted, 0, "{type_key} {format:?}");
            assert_eq!(report.counts.dropped, 0, "{type_key} {format:?}");
            assert_eq!(
                report.completeness,
                Completeness::Complete,
                "{type_key} {format:?}"
            );
            let document = read_exported(&bytes, format);
            let entities: Vec<&EntityType> = document.model_space_entities().collect();
            assert_eq!(entities.len(), 1, "{type_key} {format:?}");
            match (&entities[0], record.ray) {
                (EntityType::XLine(xline), false) => {
                    assert_eq!(xline.base_point, Vector3::new(1.0, 2.0, 3.0));
                    let unit = 1.0f64 / 2.0f64.sqrt();
                    assert!((xline.direction.x - unit).abs() < 1e-12);
                    assert!((xline.direction.y - unit).abs() < 1e-12);
                    assert_eq!(xline.direction.z, 0.0);
                }
                (EntityType::Ray(ray), true) => {
                    assert_eq!(ray.base_point, Vector3::new(3.0, 4.0, 0.0));
                    assert_eq!(ray.direction, Vector3::new(0.0, 1.0, 0.0));
                }
                (other, _) => panic!("expected the construct entity, got {other:?} ({format:?})"),
            }
        }
    }
}
#[test]
pub(crate) fn an_imported_mtext_type_key_wins_over_the_value_content() {
    // An MTEXT imported from DXF keeps its raw value, where a paragraph break
    // is the literal `\P` escape rather than a newline. Exporting it as TEXT
    // would print that escape and drop the wrap boundary: silent data loss.
    let (bytes, report) = export_text_as("AcDbMText", "a\\Pb", Some(5.0));
    match &read_entities(&bytes)[0] {
        EntityType::MText(mtext) => {
            assert_eq!(mtext.value, "a\\Pb", "value must be written verbatim");
            assert!(
                (mtext.rectangle_width - 5.0).abs() < 1e-9,
                "group 41 must carry the wrap width, got {}",
                mtext.rectangle_width
            );
        }
        other => panic!("expected MTEXT, got {other:?}"),
    }
    // The type key already said MTEXT and a `\P` value is written verbatim, so
    // nothing is converted; the wrap width is carried by group 41.
    assert_eq!(report.counts.exact, 1);
    assert!(!report
        .entries
        .iter()
        .any(|e| e.code == "export.converted.text_mtext"));
}
#[test]
pub(crate) fn created_text_with_a_newline_still_exports_as_mtext() {
    // Compatibility path: domain-created multi-line text has the `AcDbText`
    // type key (the domain has no MTEXT key of its own), so the newline
    // heuristic must keep promoting it.
    let (bytes, report) = export_text_as("AcDbText", "LINE1\nLINE2", None);
    match &read_entities(&bytes)[0] {
        // acadrust 0.7.0 writes the line break as the stream-level newline
        // encoding and reads it back as a newline, not as the \\P escape.
        EntityType::MText(mtext) => assert_eq!(mtext.value, "LINE1\nLINE2"),
        other => panic!("expected MTEXT, got {other:?}"),
    }
    assert_eq!(report.counts.converted, 1);
    assert!(report
        .entries
        .iter()
        .any(|e| e.code == "export.converted.text_mtext"));
}
#[test]
pub(crate) fn a_single_line_acdbtext_stays_a_text_entity() {
    let (bytes, report) = export_text_as("AcDbText", "HELLO", None);
    match &read_entities(&bytes)[0] {
        EntityType::Text(text) => assert_eq!(text.value, "HELLO"),
        other => panic!("expected TEXT, got {other:?}"),
    }
    assert_eq!(report.counts.exact, 1);
    assert_eq!(report.counts.converted, 0);
}
#[test]
pub(crate) fn an_acdbmtext_without_a_paragraph_mark_is_still_mtext() {
    // The type key alone decides, so no content heuristic is needed here.
    // `wrap_width: None` must not fabricate a width: acadrust's DXF writer
    // always emits group 41, so the absent boundary is the DXF "no width
    // limit" 0.0 rather than `MText::new()`'s placeholder 10.0.
    let (bytes, report) = export_text_as("AcDbMText", "SINGLE", None);
    match &read_entities(&bytes)[0] {
        EntityType::MText(mtext) => {
            assert_eq!(mtext.value, "SINGLE");
            assert_eq!(mtext.rectangle_width, 0.0);
        }
        other => panic!("expected MTEXT, got {other:?}"),
    }
    // The type key already said MTEXT and the value needs no rewrite, so the
    // mapping is faithful to the database (`wrap_width: None` is written as the
    // DXF "no width limit" 0.0, never a fabricated value).
    assert_eq!(report.counts.exact, 1);
}

#[test]
pub(crate) fn an_imported_construct_line_round_trips_as_xline_and_ray() {
    let dxf = "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
0\nSECTION\n2\nENTITIES\n\
0\nXLINE\n5\n11\n8\n0\n10\n0\n20\n0\n30\n0\n11\n1\n21\n0\n31\n0\n\
0\nRAY\n5\n12\n8\n0\n10\n0\n20\n5\n30\n0\n11\n0\n21\n1\n31\n0\n\
0\nENDSEC\n0\nEOF\n";
    let db = import_bytes(dxf.as_bytes());
    for (type_key, expected_ray, base, direction) in [
        ("AcDbXline", false, p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0)),
        ("AcDbRay", true, p(0.0, 5.0, 0.0), p(0.0, 1.0, 0.0)),
    ] {
        let stored = db
            .entities()
            .find(|entity| entity.object.type_key == type_key)
            .unwrap_or_else(|| panic!("{type_key} was not imported"));
        let record = db
            .entity_construct_line(stored.id)
            .unwrap_or_else(|| panic!("{type_key} has no retained construct record"));
        assert_eq!(record.ray, expected_ray, "{type_key}");
        assert_eq!(record.base, base, "{type_key}");
        assert_eq!(record.direction, direction, "{type_key}");
    }

    for format in [ExportFormat::DxfText, ExportFormat::Dwg] {
        let (bytes, report) = export_db_format(&db, format);
        assert_eq!(report.counts.exact, 2, "{format:?}: {:?}", report.entries);
        assert_eq!(
            report.counts.converted, 0,
            "{format:?}: {:?}",
            report.entries
        );
        assert_eq!(report.counts.dropped, 0, "{format:?}: {:?}", report.entries);
        let document = read_exported(&bytes, format);
        let mut saw_xline = false;
        let mut saw_ray = false;
        for entity in document.model_space_entities() {
            match entity {
                EntityType::XLine(xline) => {
                    saw_xline = true;
                    assert_eq!(xline.base_point, Vector3::new(0.0, 0.0, 0.0));
                    assert_eq!(xline.direction, Vector3::new(1.0, 0.0, 0.0));
                }
                EntityType::Ray(ray) => {
                    saw_ray = true;
                    assert_eq!(ray.base_point, Vector3::new(0.0, 5.0, 0.0));
                    assert_eq!(ray.direction, Vector3::new(0.0, 1.0, 0.0));
                }
                other => panic!("unexpected entity {other:?} in {format:?}"),
            }
        }
        assert!(
            saw_xline && saw_ray,
            "{format:?}: xline={saw_xline} ray={saw_ray}"
        );
    }
}

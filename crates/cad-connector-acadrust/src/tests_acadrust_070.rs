//! Contract tests for capabilities unlocked by acadrust 0.7.0.
//!
//! Two upstream additions are exercised end to end through the real DXF writer
//! and reader: the entity-level DSTYLE override (`dim_style_in_effect`) and
//! `Leader::hookline_start`, which together place a leader hook at the size
//! the entity's own override asks for.

use super::*;
use cad_db::DrawingDatabase;

fn import_doc(doc: &acadrust::CadDocument) -> DrawingDatabase {
    let bytes = acadrust::DxfWriter::new(doc)
        .write_to_vec()
        .expect("the synthetic drawing writes");
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: std::sync::Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    AcadrustImporter::new()
        .import(&request, &|| false)
        .expect("the synthetic drawing imports")
        .database
}

fn dsttyle_override(arrow_size: f64) -> acadrust::xdata::ExtendedData {
    use acadrust::xdata::{ExtendedData, ExtendedDataRecord, XDataValue};
    let mut record = ExtendedDataRecord::new("ACAD");
    record.add_value(XDataValue::String("DSTYLE".into()));
    record.add_value(XDataValue::ControlString("{".into()));
    record.add_value(XDataValue::Integer16(41)); // DIMASZ
    record.add_value(XDataValue::Real(arrow_size));
    record.add_value(XDataValue::ControlString("}".into()));
    let mut data = ExtendedData::new();
    data.add_record(record);
    data
}

fn leader_with_dstyle(vertices: &[[f64; 2]], override_arrow: Option<f64>) -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let mut style = acadrust::tables::DimStyle::new("HOOK");
    style.dimasz = 3.0;
    style.dimscale = 1.0;
    doc.dim_styles.add_or_replace(style);

    let mut leader = acadrust::entities::Leader::new();
    leader.dimension_style = "HOOK".into();
    leader.vertices = vertices
        .iter()
        .map(|p| acadrust::Vector3::new(p[0], p[1], 0.0))
        .collect();
    leader.horizontal_direction = acadrust::Vector3::UNIT_X;
    leader.arrow_enabled = false;
    leader.hookline_enabled = true;
    if let Some(size) = override_arrow {
        leader.common.extended_data = dsttyle_override(size);
    }
    doc.add_entity(EntityType::Leader(leader))
        .expect("add leader");
    doc
}

fn polylines(database: &DrawingDatabase) -> Vec<Vec<[f64; 2]>> {
    fn collect(geometry: &SemanticGeometry, out: &mut Vec<Vec<[f64; 2]>>) {
        match geometry {
            SemanticGeometry::Compound(children) => {
                for child in children {
                    collect(child, out);
                }
            }
            SemanticGeometry::Polyline { points, .. } => {
                out.push(points.iter().map(|p| [p.x, p.y]).collect::<Vec<[f64; 2]>>())
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for entity in database.entities() {
        collect(&entity.geometry, &mut out);
    }
    out
}

#[test]
fn leader_hook_uses_the_dsty_override_arrow_size() {
    let database = import_doc(&leader_with_dstyle(
        &[[0.0, 0.0], [10.0, 0.0], [10.0, 5.0]],
        Some(4.0),
    ));
    let lines = polylines(&database);
    assert_eq!(lines.len(), 2, "path and hook: {lines:?}");
    let hook = lines
        .iter()
        .find(|line| line.len() == 2)
        .expect("the hook segment");
    assert!(
        (hook[0][0] - 6.0).abs() < 1e-9 && (hook[0][1] - 5.0).abs() < 1e-9,
        "the DSTYLE DIMASZ 4 ends the last segment 4 before the last vertex: {hook:?}"
    );
    assert_eq!(hook[1], [10.0, 5.0]);
}

#[test]
fn leader_hook_falls_back_to_the_table_style_arrow_size() {
    let database = import_doc(&leader_with_dstyle(
        &[[0.0, 0.0], [10.0, 0.0], [10.0, 5.0]],
        None,
    ));
    let lines = polylines(&database);
    let hook = lines
        .iter()
        .find(|line| line.len() == 2)
        .expect("the hook segment");
    assert!(
        (hook[0][0] - 7.0).abs() < 1e-9,
        "the style's DIMASZ 3 places the hook at x = 7: {hook:?}"
    );
}

// ---- Proxy graphics: saved graphics of any class (synthetic, acadrust 0.7.0
// encoder-built bytes) ----
//
// These tests build the proxy metafile with acadrust 0.7.0's own
// `CheckedProxyGraphics::encode_checked` (its public typed encoder) and import
// it through the real DXF writer/reader. They are synthetic: no real vendor
// sample was used, so they prove the byte-source selection and the decoder
// layout contract, not vendor compatibility.

fn typed_proxy_graphics() -> Vec<u8> {
    use acadrust::{CheckedProxyGraphicRecord, CheckedProxyGraphics, ProxyGraphicCommand};
    let records = vec![
        CheckedProxyGraphicRecord::Command(ProxyGraphicCommand::XLine([
            acadrust::Vector3::new(0.0, 0.0, 0.0),
            acadrust::Vector3::new(4.0, 0.0, 0.0),
        ])),
        CheckedProxyGraphicRecord::Command(ProxyGraphicCommand::LwPolyline(Box::new(
            acadrust::ProxyLwPolyline {
                flags: 512,
                const_width: None,
                elevation: Some(1.0),
                thickness: None,
                extrusion: None,
                points: vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0]],
                bulges: Vec::new(),
                vertex_ids: Vec::new(),
                widths: Vec::new(),
            },
        ))),
    ];
    CheckedProxyGraphics { records }
        .encode_checked()
        .expect("the synthetic typed proxy graphics encode")
}

fn proxy_entity_with_graphics(graphics: Vec<u8>, common_graphics: Option<Vec<u8>>) -> EntityType {
    let mut common = EntityCommon::default();
    common.graphic_data = common_graphics;
    let data = acadrust::entities::ProxyEntityData {
        proxy_id: 498,
        class_id: 499,
        dxf_subclass: String::new(),
        version: 0,
        dwg_version: 0,
        maintenance_version: 0,
        from_dxf: false,
        graphics: acadrust::objects::ProxyPayload::from_bytes(&graphics),
        payload: acadrust::objects::ProxyPayload::default(),
        text_payload: acadrust::objects::ProxyPayload::default(),
        object_ids: Vec::new(),
        dxf_data: Vec::new(),
    };
    EntityType::Extended(Box::new(acadrust::entities::ExtendedEntity {
        common,
        data: acadrust::entities::ExtendedEntityData::Proxy(data),
    }))
}

fn empty_import_request() -> ImportRequest {
    ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: std::sync::Arc::from(Vec::<u8>::new().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    }
}

#[test]
fn proxy_entity_saved_graphics_are_imported_as_geometry() {
    let mut doc = acadrust::CadDocument::new();
    doc.add_entity(proxy_entity_with_graphics(typed_proxy_graphics(), None))
        .expect("add the ACAD_PROXY_ENTITY");
    let bytes = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("the synthetic drawing writes");
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: std::sync::Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    let imported = AcadrustImporter::new()
        .import(&request, &|| false)
        .expect("the synthetic drawing imports");
    assert!(
        !imported
            .report
            .diagnostics
            .iter()
            .any(|d| d.code == "import.proxy_no_cache"),
        "the saved ACAD_PROXY_ENTITY graphics must be decoded, not reported missing: {:?}",
        imported.report.diagnostics
    );
    let entity = imported
        .database
        .entities()
        .next()
        .expect("the proxy entity reaches the database");
    assert_eq!(entity.object.type_key, "ACAD_PROXY_ENTITY");
    let SemanticGeometry::Compound(children) = &entity.geometry else {
        panic!(
            "expected Compound(Line, Polyline) from the saved graphics, got {:?}",
            entity.geometry
        );
    };
    assert_eq!(
        children.len(),
        2,
        "one saved graphics stream yields XLine + LwPolyline once, not duplicate geometry"
    );
    match &children[0] {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(
                *start,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0
                }
            );
            assert_eq!(
                *end,
                Point3 {
                    x: 4.0,
                    y: 0.0,
                    z: 0.0
                }
            );
        }
        other => panic!("expected the XLine segment, got {other:?}"),
    }
    match &children[1] {
        SemanticGeometry::Polyline { points, closed, .. } => {
            assert!(*closed, "the LwPolyline closed flag is kept");
            assert_eq!(points.len(), 3);
            assert_eq!(
                points[0],
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0
                }
            );
            assert_eq!(
                points[1],
                Point3 {
                    x: 2.0,
                    y: 0.0,
                    z: 1.0
                }
            );
            assert_eq!(
                points[2],
                Point3 {
                    x: 2.0,
                    y: 1.0,
                    z: 1.0
                }
            );
        }
        other => panic!("expected the LwPolyline, got {other:?}"),
    }
    let attributes = imported.database.entity_render_attributes(entity.id);
    assert_eq!(attributes.geometry_source, GeometrySource::ProxyCache);
    let capability = imported
        .report
        .capabilities
        .iter()
        .find(|capability| capability.type_key == "ACAD_PROXY_ENTITY")
        .expect("the proxy entity is reported as a capability");
    assert_eq!(
        capability.semantic,
        SupportStatus::Partial,
        "an XLine reduced to its defining segment is Partial, never Complete"
    );
}

#[test]
fn proxy_graphics_bytes_prefer_the_entity_saved_graphics_over_common_data() {
    use acadrust::{CheckedProxyGraphicRecord, CheckedProxyGraphics, ProxyGraphicCommand};
    let xline = |first: [f64; 3], second: [f64; 3]| {
        CheckedProxyGraphics {
            records: vec![CheckedProxyGraphicRecord::Command(
                ProxyGraphicCommand::XLine([
                    acadrust::Vector3::new(first[0], first[1], first[2]),
                    acadrust::Vector3::new(second[0], second[1], second[2]),
                ]),
            )],
        }
        .encode_checked()
        .expect("the synthetic XLine encodes")
    };
    let saved = xline([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let common_graphics = xline([100.0, 0.0, 0.0], [101.0, 0.0, 0.0]);
    let expected_saved = saved.clone();
    let entity = proxy_entity_with_graphics(saved, Some(common_graphics));
    assert_eq!(
        entity.proxy_graphics_bytes().as_deref(),
        Some(expected_saved.as_slice()),
        "acadrust's proxy_graphics_bytes prefers the entity's saved proxy data"
    );
    let request = empty_import_request();
    let acad = acadrust::CadDocument::new();
    let mut builder =
        ImporterBuilder::new(&request, &acad, ReadStats::default(), compute_identity(&[]));
    let common = entity.common().clone();
    let (geometry, completeness) = builder.convert(&entity, &common);
    let SemanticGeometry::Line { start, end } = geometry else {
        panic!("expected exactly the entity-saved XLine, got {geometry:?}");
    };
    assert_eq!(
        start,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0
        }
    );
    assert_eq!(
        end,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0
        }
    );
    assert!(
        matches!(completeness, Completeness::Partial(_)),
        "the reduced XLine is Partial: {completeness:?}"
    );
}

#[test]
fn proxy_without_cache_is_reported_and_a_malformed_cache_fails_closed() {
    let request = empty_import_request();
    let acad = acadrust::CadDocument::new();
    let mut builder =
        ImporterBuilder::new(&request, &acad, ReadStats::default(), compute_identity(&[]));

    // Empty graphics on both sources counts as no cache: the explicit
    // import.proxy_no_cache diagnostic and a Missing placeholder stay.
    let empty = proxy_entity_with_graphics(Vec::new(), None);
    let common = empty.common().clone();
    let (geometry, completeness) = builder.convert(&empty, &common);
    assert!(matches!(geometry, SemanticGeometry::Opaque { .. }));
    assert!(matches!(completeness, Completeness::Missing(_)));
    assert!(builder
        .diagnostics
        .iter()
        .any(|d| d.code == "import.proxy_no_cache"));

    // A framing-level malformed metafile fails closed with import.proxy_error
    // and never emits guessed geometry.
    let malformed = proxy_entity_with_graphics(vec![0u8, 0, 0], None);
    let common = malformed.common().clone();
    let (geometry, completeness) = builder.convert(&malformed, &common);
    assert!(matches!(geometry, SemanticGeometry::Opaque { .. }));
    assert!(matches!(completeness, Completeness::Partial(_)));
    assert!(builder
        .diagnostics
        .iter()
        .any(|d| d.code == "import.proxy_error"));
}

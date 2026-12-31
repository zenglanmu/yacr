use super::*;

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

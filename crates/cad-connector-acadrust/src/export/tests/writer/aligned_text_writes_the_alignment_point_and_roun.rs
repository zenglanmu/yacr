#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn aligned_text_writes_the_alignment_point_and_round_trips() {
    let (bytes, report) = export_one(SemanticGeometry::Text {
        text: "X".into(),
        position: p(3.0, 4.0, 0.0),
        style: StyleId(0),
        height: 1.0,
        rotation: 0.0,
        font: None,
        h_align: TextAlignH::Center,
        v_align: TextAlignV::Middle,
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    });
    assert_eq!(report.counts.exact, 1);
    match &read_entities(&bytes)[0] {
        EntityType::Text(text) => {
            assert_eq!(
                text.alignment_point,
                Some(Vector3::new(3.0, 4.0, 0.0)),
                "non-default alignment must anchor at the alignment point"
            );
        }
        other => panic!("expected TEXT, got {other:?}"),
    }
    // Re-import picks the alignment point as the position (inverse of import).
    let reimported = import_bytes(&bytes);
    let position = reimported
        .entities()
        .find_map(|e| match &e.geometry {
            SemanticGeometry::Text { position, .. } => Some(*position),
            _ => None,
        })
        .expect("text reimports");
    assert_point(position, p(3.0, 4.0, 0.0));
}
#[test]
pub(crate) fn mtext_writes_the_attachment_point() {
    let (bytes, report) = export_one(SemanticGeometry::Text {
        text: "A\nB".into(),
        position: p(1.0, 2.0, 0.0),
        style: StyleId(0),
        height: 1.0,
        rotation: 0.0,
        font: None,
        h_align: TextAlignH::Right,
        v_align: TextAlignV::Top,
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    });
    match &read_entities(&bytes)[0] {
        EntityType::MText(mtext) => {
            assert_eq!(
                mtext.attachment_point,
                acadrust::entities::AttachmentPoint::TopRight
            );
        }
        other => panic!("expected MTEXT, got {other:?}"),
    }
    assert!(report
        .entries
        .iter()
        .any(|e| e.code == "export.converted.text_mtext"));
}
#[test]
pub(crate) fn dynamic_block_visibility_exports_only_visible_members() {
    let mut builder = base_builder();
    for (id, y) in [(2u128, 0.0), (3u128, 1.0)] {
        builder
            .insert_entity(entity(
                id,
                SemanticGeometry::Line {
                    start: p(0.0, y, 0.0),
                    end: p(1.0, y, 0.0),
                },
                SpaceId::Block(BlockId(1)),
                0,
            ))
            .unwrap();
    }
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2), EntityId(3)],
            dynamic_visibility: Some(DynamicBlockVisibility {
                member_entities: vec![EntityId(2), EntityId(3)],
                states: vec![DynamicBlockState {
                    name: "A".into(),
                    entities: vec![EntityId(2)],
                }],
                active_state: Some("A".into()),
            }),
        })
        .unwrap();
    let mut transform = Transform3::identity();
    transform.matrix[0][3] = 10.0;
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform,
                attributes: Vec::new(),
            },
            SpaceId::Model,
            0,
        ))
        .unwrap();
    let db = builder.finish().unwrap();
    let (bytes, report) = export_db(&db);
    let entities = read_entities(&bytes);
    assert_eq!(entities.len(), 1, "only the visible member is exported");
    match &entities[0] {
        EntityType::Line(line) => assert_eq!(line.start, Vector3::new(10.0, 0.0, 0.0)),
        other => panic!("expected LINE, got {other:?}"),
    }
    assert!(report
        .entries
        .iter()
        .any(|e| e.code == "export.converted.insert" && e.message.contains("visibility")));
}
#[test]
pub(crate) fn insert_cycle_is_dropped_with_an_explicit_reason() {
    let mut builder = base_builder();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_entity(entity(
            2,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
            SpaceId::Block(BlockId(1)),
            0,
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
            SpaceId::Model,
            0,
        ))
        .unwrap();
    let db = builder.finish().unwrap();
    let (bytes, report) = export_db(&db);
    assert!(read_entities(&bytes).is_empty());
    assert!(report
        .entries
        .iter()
        .any(|e| e.code == "export.dropped.insert_cycle"));
}
#[test]
pub(crate) fn insert_depth_beyond_the_limit_is_an_explicit_error() {
    let mut builder = base_builder();
    // A -> B -> C (each block's member is an INSERT of the next).
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(11)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(2),
            entities: vec![EntityId(12)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(3),
            entities: vec![EntityId(13)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_entity(entity(
            11,
            SemanticGeometry::Insert {
                block: BlockId(2),
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
            SpaceId::Block(BlockId(1)),
            0,
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            12,
            SemanticGeometry::Insert {
                block: BlockId(3),
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
            SpaceId::Block(BlockId(2)),
            0,
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            13,
            SemanticGeometry::Line {
                start: p(0.0, 0.0, 0.0),
                end: p(1.0, 0.0, 0.0),
            },
            SpaceId::Block(BlockId(3)),
            0,
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
            SpaceId::Model,
            0,
        ))
        .unwrap();
    let db = builder.finish().unwrap();
    let result = export(&ExportRequest {
        database: &db,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::default(),
        limits: ExportLimits {
            max_output_entities: 1_000_000,
            max_explode_depth: 1,
        },
        units: None,
    });
    assert!(matches!(result, Err(CadError::InvalidInput(_))));
}
#[test]
pub(crate) fn insert_applies_rotation_and_scale_in_the_right_order() {
    let mut builder = base_builder();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_entity(entity(
            2,
            SemanticGeometry::Line {
                start: p(0.0, 0.0, 0.0),
                end: p(1.0, 0.0, 0.0),
            },
            SpaceId::Block(BlockId(1)),
            0,
        ))
        .unwrap();
    // transform = translate(5,0) * rotate(90deg) * scale(2): (1,0) -> (5,2).
    let scale = Transform3 {
        matrix: [
            [2.0, 0.0, 0.0, 0.0],
            [0.0, 2.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };
    let rotate = Transform3 {
        matrix: [
            [0.0, -1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };
    let transform = Transform3::translation(p(5.0, 0.0, 0.0))
        .matrix_mul(&rotate)
        .matrix_mul(&scale);
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Insert {
                block: BlockId(1),
                transform,
                attributes: Vec::new(),
            },
            SpaceId::Model,
            0,
        ))
        .unwrap();
    let db = builder.finish().unwrap();
    let (bytes, _) = export_db(&db);
    match &read_entities(&bytes)[0] {
        EntityType::Line(line) => {
            assert!((line.start - Vector3::new(5.0, 0.0, 0.0)).length() < 1e-9);
            assert!((line.end - Vector3::new(5.0, 2.0, 0.0)).length() < 1e-9);
        }
        other => panic!("expected LINE, got {other:?}"),
    }
}
#[test]
pub(crate) fn unit_context_maps_to_insunits() {
    let db = db_with(vec![SemanticGeometry::Point(p(0.0, 0.0, 0.0))]);
    for (unit, code) in [
        (Unit::Inch, 1),
        (Unit::Foot, 2),
        (Unit::Millimeter, 4),
        (Unit::Centimeter, 5),
        (Unit::Meter, 6),
    ] {
        let (bytes, report) = export_with_units(
            &db,
            UnitContext {
                source: unit.clone(),
                display: unit.clone(),
                display_per_source: Some(1.0),
                decimal_places: 3,
            },
        );
        let doc = DxfReader::from_reader(Cursor::new(bytes))
            .unwrap()
            .read()
            .unwrap();
        assert_eq!(doc.header.insertion_units, code, "{unit:?}");
        assert!(
            !report
                .notes
                .iter()
                .any(|note| note.code.starts_with("export.note.units")),
            "{unit:?} must not report a unit fallback or scale note"
        );
    }
}
/// Audit B31: a `$INSUNITS = 5` file must come back as `$INSUNITS = 5`.
///
/// The former mapping read it as "metres with a 0.01 display scale", so the
/// exporter wrote `$INSUNITS = 6` (metres) with unchanged coordinates: every
/// length silently became 100× too long on the next open.
#[test]
pub(crate) fn centimetre_import_exports_as_insunits_five() {
    let mut source = CadDocument::new();
    source.header.insertion_units = 5;
    source
        .add_entity(EntityType::Line(acadrust::entities::Line::from_coords(
            0.0, 0.0, 0.0, 100.0, 0.0, 0.0,
        )))
        .unwrap();
    let bytes = DxfWriter::new(&source).write_to_vec().unwrap();
    let (db, units) = import_drawing_with_units(&bytes);
    assert_eq!(units.source, Unit::Centimeter);

    let (out, report) = export_with_units(&db, units);
    let reread = DxfReader::from_reader(Cursor::new(out.clone()))
        .unwrap()
        .read()
        .unwrap();
    assert_eq!(
        reread.header.insertion_units, 5,
        "a centimetre drawing must stay centimetres, not become metres"
    );
    // No coordinate is rescaled anywhere: the 100-unit line is still 100 units
    // long. Fixing the declared unit is what makes those numbers centimetres.
    match &read_entities(&out)[0] {
        EntityType::Line(line) => {
            assert!((line.start - Vector3::new(0.0, 0.0, 0.0)).length() < 1e-9);
            assert!((line.end - Vector3::new(100.0, 0.0, 0.0)).length() < 1e-9);
        }
        other => panic!("expected LINE, got {other:?}"),
    }
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code.starts_with("export.note.units")),
        "a representable context reports nothing"
    );
}

#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn entity(
    id: u128,
    geometry: SemanticGeometry,
    space: SpaceId,
    draw_order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "test".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry,
        draw_order,
    }
}
pub(crate) fn base_builder() -> DrawingDatabaseBuilder {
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
}
#[test]
pub(crate) fn oversized_polyface_mesh_is_dropped_not_corrupted() {
    // An out-of-range face index must not wrap into a negative (invisible edge)
    // or 0 (unused face) index.
    let bad_index = Mesh {
        vertices: vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 1.0, 0.0)],
        triangles: vec![[0, 1, 40000]],
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    };
    let (bytes, report) = export_one(SemanticGeometry::Mesh(bad_index));
    assert!(read_entities(&bytes).is_empty());
    assert!(report
        .entries
        .iter()
        .any(|e| e.code == "export.dropped.polyface_index_range"));

    // Too many vertices is dropped too.
    let too_many = Mesh {
        vertices: (0..32768).map(|i| p(i as f64, 0.0, 0.0)).collect(),
        triangles: Vec::new(),
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    };
    let (bytes, report) = export_one(SemanticGeometry::Mesh(too_many));
    assert!(read_entities(&bytes).is_empty());
    assert!(report
        .entries
        .iter()
        .any(|e| e.code == "export.dropped.polyface_index_range"));
}
#[test]
pub(crate) fn dangling_style_id_is_substituted_and_reported_as_a_conversion() {
    let (bytes, report) = export_one(SemanticGeometry::Text {
        text: "X".into(),
        position: p(0.0, 0.0, 0.0),
        style: StyleId(99),
        height: 1.0,
        rotation: 0.0,
        font: None,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    });
    assert_eq!(report.counts.exact, 0, "a substituted style is not exact");
    assert_eq!(report.counts.converted, 1);
    assert!(report
        .entries
        .iter()
        .any(|e| e.code == "export.converted.text" && e.message.contains("Standard")));
    match &read_entities(&bytes)[0] {
        EntityType::Text(text) => assert_eq!(text.style, "Standard"),
        other => panic!("expected TEXT, got {other:?}"),
    }
}
#[test]
pub(crate) fn by_layer_transparency_is_written_symbolically() {
    // A `ByLayer` entity must reach the file as the DXF default, i.e. with no
    // group 440 at all (acadrust's writer omits it for `Transparency::ByLayer`),
    // so the layer table's `AcCmTransparency` value keeps owning it and a layer
    // opacity edit survives a save/load. Reading the bytes back through the same
    // reader is what proves the symbolic form arrived.
    let mut builder = base_builder();
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "WALLS".into(),
            visible: true,
        })
        .unwrap();
    let mut line = entity(
        1,
        SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        SpaceId::Model,
        0,
    );
    line.layer = LayerId(1);
    builder.insert_entity(line).unwrap();
    builder
        .set_entity_render_attributes(
            EntityId(1),
            EntityRenderAttributes {
                clip: None,
                transparency: EntityTransparency::ByLayer,
                ..Default::default()
            },
        )
        .unwrap();
    let db = builder.finish().unwrap();

    let (bytes, report) = export_db(&db);
    // The symbolic form is *the absence* of group 440, so pin that too: an
    // explicit value would own a `440` code line here.
    let text = String::from_utf8(bytes.clone()).expect("DXF text output is ASCII");
    assert!(
        !text.lines().any(|line| line.trim() == "440"),
        "a ByLayer entity must not write group 440"
    );
    match &read_entities(&bytes)[0] {
        EntityType::Line(line) => assert_eq!(line.common.transparency, Transparency::ByLayer),
        other => panic!("expected LINE, got {other:?}"),
    }
    // The export note names transparency as one of the symbolically written
    // attributes rather than staying silent about it.
    let note = report
        .notes
        .iter()
        .find(|entry| entry.code == "export.note.style_resolved")
        .expect("the style note is always reported");
    assert!(
        note.message.contains("transparency"),
        "the note must name transparency: {}",
        note.message
    );
}
#[test]
pub(crate) fn transparency_and_linetype_scale_are_written() {
    let mut builder = base_builder();
    builder
        .insert_linetype(DbLineType {
            id: LinetypeId(1),
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([0.5, -0.25]),
            complex: false,
        })
        .unwrap();
    builder
        .insert_entity(entity(
            1,
            SemanticGeometry::Line {
                start: p(0.0, 0.0, 0.0),
                end: p(1.0, 0.0, 0.0),
            },
            SpaceId::Model,
            0,
        ))
        .unwrap();
    builder
        .set_entity_render_attributes(
            EntityId(1),
            EntityRenderAttributes {
                clip: None,
                transparency: EntityTransparency::Explicit(0.5),
                color: cad_db::EntityColor::ByLayer,
                lineweight: cad_db::EntityLineWeight::ByLayer,
                linetype: EntityLineType::Explicit {
                    name: "DASHED".into(),
                    pattern: LinetypePattern::from_elements([0.5, -0.25]),
                    scale: 2.5,
                },
                geometry_source: GeometrySource::Analytic,
                ..Default::default()
            },
        )
        .unwrap();
    let db = builder.finish().unwrap();
    let (bytes, _) = export_db(&db);
    match &read_entities(&bytes)[0] {
        EntityType::Line(line) => {
            assert_eq!(line.common.transparency, Transparency::Explicit(128));
            assert_eq!(line.common.linetype, "DASHED");
            assert!((line.common.linetype_scale - 2.5).abs() < 1e-12);
        }
        other => panic!("expected LINE, got {other:?}"),
    }
}
#[test]
pub(crate) fn by_layer_colour_is_written_symbolically_and_keeps_the_layer_colour() {
    // Colour provenance is preserved on import, so the export must not bake the
    // layer's RGB onto the entity: a `ByLayer` entity is written with no group 62
    // (the DXF spelling of "256 / by layer") and the layer table carries the
    // colour it resolves to.
    let mut builder = base_builder();
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "WALLS".into(),
            visible: true,
        })
        .unwrap();
    builder
        .set_layer_attributes(
            LayerId(1),
            cad_db::LayerAttributes {
                color: cad_db::LayerColor {
                    aci: Some(1),
                    rgb: [255, 0, 0],
                },
                ..Default::default()
            },
        )
        .unwrap();
    let mut line = entity(
        1,
        SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        SpaceId::Model,
        0,
    );
    line.layer = LayerId(1);
    builder.insert_entity(line).unwrap();
    builder
        .set_entity_render_attributes(
            EntityId(1),
            EntityRenderAttributes {
                clip: None,
                transparency: EntityTransparency::Explicit(1.0),
                color: cad_db::EntityColor::ByLayer,
                ..Default::default()
            },
        )
        .unwrap();
    let db = builder.finish().unwrap();
    let (bytes, _) = export_db(&db);

    match &read_entities(&bytes)[0] {
        EntityType::Line(line) => assert_eq!(
            line.common.color,
            acadrust::Color::ByLayer,
            "a ByLayer entity must stay symbolic, not become the layer's RGB"
        ),
        other => panic!("expected LINE, got {other:?}"),
    }

    // The pair (symbolic entity colour, layer table row) survives a round trip,
    // which is what makes a later layer colour edit take effect.
    let reimported = import_bytes(&bytes);
    let entity = reimported.entities().next().expect("one line reimports");
    assert_eq!(
        reimported.entity_render_attributes(entity.id).color,
        cad_db::EntityColor::ByLayer
    );
    let layer = reimported.layer(entity.layer).expect("the layer reimports");
    assert_eq!(layer.name, "WALLS");
    assert_eq!(
        reimported.layer_attributes(entity.layer).color,
        cad_db::LayerColor {
            aci: Some(1),
            rgb: [255, 0, 0],
        }
    );
}
#[test]
pub(crate) fn by_layer_linetype_and_lineweight_are_written_symbolically() {
    // Import preserves linetype/lineweight provenance too, so the export keeps
    // the symbolic form: group 6 = `BYLAYER` and no group 370 (its DXF code for
    // "by layer" is `-1`, which acadrust expresses by omitting the group). The
    // layer table row carries the values they resolve to.
    let mut builder = base_builder();
    builder
        .insert_linetype(DbLineType {
            id: LinetypeId(1),
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([0.5, -0.25]),
            complex: false,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "WALLS".into(),
            visible: true,
        })
        .unwrap();
    builder
        .set_layer_attributes(
            LayerId(1),
            cad_db::LayerAttributes {
                linetype: "DASHED".into(),
                lineweight: cad_db::LayerLineWeight::Hundredths(35),
                ..Default::default()
            },
        )
        .unwrap();
    let mut line = entity(
        1,
        SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(1.0, 0.0, 0.0),
        },
        SpaceId::Model,
        0,
    );
    line.layer = LayerId(1);
    builder.insert_entity(line).unwrap();
    builder
        .set_entity_render_attributes(
            EntityId(1),
            EntityRenderAttributes {
                clip: None,
                transparency: EntityTransparency::Explicit(1.0),
                color: cad_db::EntityColor::Explicit([1, 2, 3]),
                lineweight: cad_db::EntityLineWeight::ByLayer,
                linetype: EntityLineType::ByLayer,
                ..Default::default()
            },
        )
        .unwrap();
    let db = builder.finish().unwrap();
    let (bytes, report) = export_db(&db);
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.note.style_resolved"),
        "the style note must describe what is and is not flattened"
    );

    match &read_entities(&bytes)[0] {
        EntityType::Line(line) => {
            assert_eq!(
                line.common.linetype, "BYLAYER",
                "a ByLayer linetype must stay symbolic, not become the layer's pattern name"
            );
            assert_eq!(
                line.common.line_weight,
                acadrust::LineWeight::ByLayer,
                "a ByLayer lineweight must stay symbolic (no group 370)"
            );
            // The fixture stores no entity linetype scale, so the symbolic
            // entity writes the identity (group 48 is omitted as the DXF default).
            assert!((line.common.linetype_scale - 1.0).abs() < 1e-12);
        }
        other => panic!("expected LINE, got {other:?}"),
    }
    assert!(
        !String::from_utf8_lossy(&bytes).contains("0\nBYLAYER\n0\nLTYPE"),
        "a symbolic entity linetype must not create a linetype table row named BYLAYER"
    );

    // The pair (symbolic entity values, layer row) survives a round trip, which
    // is what makes a later layer linetype/lineweight edit take effect.
    let reimported = import_bytes(&bytes);
    let entity = reimported.entities().next().expect("one line reimports");
    let attributes = reimported.entity_render_attributes(entity.id);
    assert_eq!(attributes.linetype, EntityLineType::ByLayer);
    assert_eq!(attributes.lineweight, cad_db::EntityLineWeight::ByLayer);
    let layer_attributes = reimported.layer_attributes(entity.layer);
    assert_eq!(layer_attributes.linetype.to_ascii_uppercase(), "DASHED");
    assert_eq!(
        layer_attributes.lineweight,
        cad_db::LayerLineWeight::Hundredths(35)
    );
}

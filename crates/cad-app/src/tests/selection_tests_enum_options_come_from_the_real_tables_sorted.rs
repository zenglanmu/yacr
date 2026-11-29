#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn enum_options_come_from_the_real_tables_sorted() {
    use cad_db::{LineType, LinetypePattern};

    let mut b = DrawingDatabaseBuilder::new(DatabaseId(5));
    for (id, name) in [(0, "0"), (1, "WALLS"), (2, "DOORS")] {
        b.insert_layer(Layer {
            id: LayerId(id),
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    for (id, name) in [(0, "DASHDOT"), (1, "CONTINUOUS")] {
        b.insert_linetype(LineType {
            id: cad_domain::LinetypeId(id),
            name: name.into(),
            pattern: LinetypePattern::continuous(),
            complex: false,
        })
        .unwrap();
    }
    b.insert_entity(entity(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        LayerId(1),
    ))
    .unwrap();
    let db = b.finish().unwrap();

    assert_eq!(
        enum_options(&db, "layer"),
        vec!["0".to_string(), "DOORS".to_string(), "WALLS".to_string()]
    );
    assert_eq!(
        enum_options(&db, "linetype"),
        vec![
            "ByBlock".to_string(),
            "ByLayer".to_string(),
            "CONTINUOUS".to_string(),
            "DASHDOT".to_string(),
        ],
        "the real table names plus the symbolic values the grammar accepts"
    );
    // A key with no named table has no fabricated options.
    assert!(enum_options(&db, "color").is_empty());

    let props = SelectionProperties::extract(
        &db,
        &SelectionSet::from_refs([ref_of(DocumentId(5), EntityId(1))]),
    );
    let layer = props.rows.iter().find(|row| row.key == "layer").unwrap();
    assert_eq!(layer.kind, PropertyKind::Enum);
    assert_eq!(
        layer.options,
        vec!["0".to_string(), "DOORS".to_string(), "WALLS".to_string()]
    );
}
#[test]
pub(crate) fn enum_options_are_capped_after_sorting() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(6));
    let total = MAX_ENUM_OPTIONS + 8;
    for id in 0..total {
        b.insert_layer(Layer {
            id: LayerId(id as u128),
            name: format!("L{id:04}"),
            visible: true,
        })
        .unwrap();
    }
    b.insert_entity(entity(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        LayerId(0),
    ))
    .unwrap();
    let db = b.finish().unwrap();
    let options = enum_options(&db, "layer");
    assert_eq!(options.len(), MAX_ENUM_OPTIONS);
    // Sorted first, then capped: the list stays deterministic.
    assert_eq!(options[0], format!("L{:04}", 0));
    assert_eq!(
        options[MAX_ENUM_OPTIONS - 1],
        format!("L{:04}", MAX_ENUM_OPTIONS - 1)
    );
}
#[test]
pub(crate) fn layer_is_editable_only_for_a_directly_addressed_entity() {
    let db = database();
    let reference = ref_of(DocumentId(1), EntityId(1));
    let entity = db.entity(EntityId(1)).unwrap();
    assert!(property_row_editable(&db, &reference, entity, "layer"));
    // Keys without a write path stay read-only, including text content.
    for key in ["id", "length", "text", "closed", "font"] {
        assert!(
            !property_row_editable(&db, &reference, entity, key),
            "{key} must stay read-only in this lane"
        );
    }

    let props = SelectionProperties::extract(&db, &SelectionSet::from_refs([reference.clone()]));
    let layer = props.rows.iter().find(|row| row.key == "layer").unwrap();
    assert!(layer.editable);
    assert_eq!(layer.options, vec!["0".to_string()]);

    // A block-instance member is not directly addressable: the future write
    // path addresses top-level entities (same rule as text editing).
    let instance = SelectionRef {
        instance: InstancePath(vec![EntityId(3)]),
        ..reference
    };
    let rows = entity_property_rows(&db, &instance, entity);
    let layer = rows.iter().find(|row| row.key == "layer").unwrap();
    assert!(!layer.editable);
}
#[test]
pub(crate) fn multi_selection_row_is_editable_only_when_every_ref_supports_it() {
    let db = database();
    // Entity 1 is a top-level ref; entity 2 is reached through an instance path,
    // so its layer has no direct write target.
    let set = SelectionSet::from_refs([
        ref_of(DocumentId(1), EntityId(1)),
        SelectionRef {
            instance: InstancePath(vec![EntityId(3)]),
            ..ref_of(DocumentId(1), EntityId(2))
        },
    ]);
    let props = SelectionProperties::extract(&db, &set);
    let layer = props.rows.iter().find(|row| row.key == "layer").unwrap();
    assert_eq!(layer.value.as_deref(), Some("0 (0)"));
    assert!(!layer.mixed);
    assert!(
        !layer.editable,
        "one ref cannot write it, so the row is not editable"
    );
}
#[test]
pub(crate) fn unresolved_entity_is_reported_honestly() {
    let db = database();
    let set = SelectionSet::from_refs([ref_of(DocumentId(1), EntityId(999))]);
    let props = SelectionProperties::extract(&db, &set);
    assert_eq!(props.count, 1);
    let status = props
        .rows
        .iter()
        .find(|r| r.key == "status")
        .and_then(|r| r.value.clone());
    assert_eq!(status.as_deref(), Some("unresolved"));
}
#[test]
pub(crate) fn text_without_font_is_explicitly_unknown() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(2));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(entity(
        7,
        SemanticGeometry::Text {
            text: "标注".into(),
            position: point(0.0, 0.0),
            style: StyleId(0),
            height: 2.5,
            rotation: 0.0,
            font: None,
            h_align: cad_domain::TextAlignH::Left,
            v_align: cad_domain::TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
        LayerId(0),
    ))
    .unwrap();
    let db = b.finish().unwrap();
    let props = SelectionProperties::extract(
        &db,
        &SelectionSet::from_refs([ref_of(DocumentId(2), EntityId(7))]),
    );
    let font = props
        .rows
        .iter()
        .find(|r| r.key == "font")
        .and_then(|r| r.value.clone());
    assert_eq!(font.as_deref(), Some("unknown"));
}
#[test]
pub(crate) fn image_and_mask_report_only_stored_metadata() {
    let rows = geometry_property_rows(&SemanticGeometry::Image {
        origin: point(1.0, 2.0),
        u: point(0.5, 0.0),
        v: point(0.0, 0.25),
        pixels: [640.0, 480.0],
        file: Some("logo.png".into()),
        clip: None,
        visible: true,
        adjust: cad_domain::ImageAdjust::default(),
    });
    let value = |key: &str| {
        rows.iter()
            .find(|r| r.key == key)
            .and_then(|r| r.value.clone())
    };
    assert_eq!(value("pixels").as_deref(), Some("640 x 480"));
    assert_eq!(value("file").as_deref(), Some("logo.png"));
    assert_eq!(value("visible").as_deref(), Some("true"));
    assert_eq!(value("length"), None);

    let mask_rows = geometry_property_rows(&SemanticGeometry::Mask {
        boundary: vec![point(0.0, 0.0), point(1.0, 0.0), point(1.0, 1.0)],
        inverted: true,
    });
    let value = |key: &str| {
        mask_rows
            .iter()
            .find(|r| r.key == key)
            .and_then(|r| r.value.clone())
    };
    assert_eq!(value("boundary").as_deref(), Some("3"));
    assert_eq!(value("inverted").as_deref(), Some("true"));
}
/// A MULTILEADER, optionally with text content (`None` = content-less).
pub(crate) fn leader_geometry(text: Option<&str>) -> SemanticGeometry {
    use cad_domain::{
        MLeaderContent, MLeaderLine, MLeaderPathType, MLeaderReserved, MLeaderRoot,
        MLeaderStyleValues, MLeaderText, MultiLeaderGeometry, MultiLeaderParts, PlaneFrame,
        StyleId,
    };
    let (geometry, _) = MultiLeaderGeometry::from_import(MultiLeaderParts {
        style: MLeaderStyleValues {
            path_type: MLeaderPathType::StraightLineSegments,
            enable_landing: true,
            enable_dogleg: true,
            landing_distance: 2.0,
            landing_gap: 0.1,
            arrowhead_size: 0.5,
            text_height: 0.2,
            text_style: StyleId(0),
            text_style_name: "Standard".into(),
            text_font: None,
            scale_factor: 1.0,
            text_angle_type: MLeaderTextAngle::Horizontal,
        },
        style_name: "Standard".into(),
        override_mask: 0,
        content: if text.is_some() {
            MLeaderContent::Text
        } else {
            MLeaderContent::None
        },
        text: MLeaderText {
            string: text.unwrap_or_default().into(),
            location: point(10.0, 5.0),
            rotation: 0.0,
            height: 0.2,
            width: 0.0,
            attachment_point: 2,
            left_attachment: 2,
        },
        roots: vec![MLeaderRoot {
            leader_index: 0,
            landing_point: point(10.0, 5.0),
            dogleg_vector: point(1.0, 0.0),
            dogleg_length: 2.0,
        }],
        lines: vec![MLeaderLine {
            root_index: 0,
            index: 0,
            points: vec![point(0.0, 0.0), point(8.0, 0.0)],
            path_type: MLeaderPathType::StraightLineSegments,
            override_flags: 0,
            arrowhead_size: 0.5,
            arrowhead_handle: None,
        }],
        reserved: MLeaderReserved::default(),
        plane: PlaneFrame::default(),
    });
    SemanticGeometry::MultiLeader(Box::new(geometry))
}
#[test]
pub(crate) fn selection_text_carries_multileader_text_and_stays_none_for_the_rest() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(entity(
        1,
        leader_geometry(Some("LEADER\\PNOTE")),
        LayerId(0),
    ))
    .unwrap();
    b.insert_entity(entity(2, leader_geometry(None), LayerId(0)))
        .unwrap();
    b.insert_entity(entity(
        3,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        LayerId(0),
    ))
    .unwrap();
    let database = b.finish().unwrap();
    let doc = DocumentId(1);

    let text_for = |refs: Vec<SelectionRef>| {
        let set = SelectionSet::from_refs(refs);
        SelectionProperties::extract(&database, &set).text
    };

    // The leader's raw string is the editable text (never a `\P` mapping).
    assert_eq!(
        text_for(vec![ref_of(doc, EntityId(1))]),
        Some("LEADER\\PNOTE".to_string())
    );
    // Content-less leader and a non-text entity: no editable text.
    assert_eq!(text_for(vec![ref_of(doc, EntityId(2))]), None);
    assert_eq!(text_for(vec![ref_of(doc, EntityId(3))]), None);
    // Multi-selection: never one object's string.
    assert_eq!(
        text_for(vec![ref_of(doc, EntityId(1)), ref_of(doc, EntityId(3))]),
        None
    );
    // An instance path or sub-element is never reached into.
    assert_eq!(
        text_for(vec![SelectionRef {
            instance: InstancePath(vec![EntityId(3)]),
            ..ref_of(doc, EntityId(1))
        }]),
        None
    );
    assert_eq!(
        text_for(vec![SelectionRef {
            sub_element: Some(cad_domain::SubElementId {
                source_key: "face0".into(),
                topology_revision: Revision(0),
            }),
            ..ref_of(doc, EntityId(1))
        }]),
        None
    );
}
/// The same fixture entity with an explicit source class (`AcDbText` /
/// `AcDbMText`), which is what the multiline capability keys off.
pub(crate) fn entity_typed(
    id: u128,
    type_key: &str,
    geometry: SemanticGeometry,
    layer: LayerId,
) -> DbEntity {
    let mut entity = entity(id, geometry, layer);
    entity.object.type_key = type_key.into();
    entity
}
pub(crate) fn text_geometry(text: &str) -> SemanticGeometry {
    SemanticGeometry::Text {
        text: text.into(),
        position: point(0.0, 0.0),
        style: StyleId(0),
        height: 2.5,
        rotation: 0.0,
        font: None,
        h_align: cad_domain::TextAlignH::Left,
        v_align: cad_domain::TextAlignV::Baseline,
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    }
}

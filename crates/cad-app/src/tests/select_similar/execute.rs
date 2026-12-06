#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::LayerAttributes;

pub(crate) fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}
pub(crate) fn model_ref(entity: EntityId) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn model_ids(app: &Application) -> Vec<(EntityId, &'static str)> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .iter()
        .map(|entity| {
            let kind = match &entity.geometry {
                SemanticGeometry::Line { .. } => "line",
                SemanticGeometry::Circle { .. } => "circle",
                _ => "other",
            };
            (entity.id, kind)
        })
        .collect()
}
pub(crate) fn two_lines_and_a_circle() -> (Application, SessionState, Vec<EntityId>, EntityId) {
    let (mut app, mut session) = application_with_document();
    for (start, end) in [((0.0, 0.0), (1.0, 0.0)), ((0.0, 1.0), (1.0, 1.0))] {
        execute(
            &mut app,
            &mut session,
            CommandId::CreateLine,
            CommandPayload::Points(vec![point(start.0, start.1), point(end.0, end.1)]),
        )
        .expect("LINE is created");
    }
    execute(
        &mut app,
        &mut session,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![point(5.0, 5.0), point(7.0, 5.0)]),
    )
    .expect("CIRCLE is created");

    let ids = model_ids(&app);
    let lines: Vec<EntityId> = ids
        .iter()
        .filter(|(_, kind)| *kind == "line")
        .map(|(id, _)| *id)
        .collect();
    let circle = ids
        .iter()
        .find(|(_, kind)| *kind == "circle")
        .map(|(id, _)| *id)
        .expect("one circle");
    assert_eq!(lines.len(), 2, "two model-space LINE entities");
    (app, session, lines, circle)
}

// ---------------------------------------------------------------------------
// A fixture with one deliberate difference per similarity dimension.
// ---------------------------------------------------------------------------
pub(crate) fn base_attributes() -> EntityRenderAttributes {
    EntityRenderAttributes {
        clip: None,
        transparency: EntityTransparency::Explicit(0.5),
        color: EntityColor::Explicit([255, 0, 0]),
        lineweight: EntityLineWeight::Explicit(0.35),
        linetype: EntityLineType::Explicit {
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([0.5, -0.25]),
            scale: 1.0,
        },
        linetype_scale: 1.0,
        ..EntityRenderAttributes::default()
    }
}
pub(crate) fn line_entity(id: u128, layer: LayerId, space: SpaceId, y: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry: SemanticGeometry::Line {
            start: point(0.0, y),
            end: point(10.0, y),
        },
        draw_order: id as i64,
    }
}
pub(crate) fn circle_entity(id: u128, layer: LayerId, space: SpaceId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry: SemanticGeometry::Circle {
            center: point(5.0, 5.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 2.0,
        },
        draw_order: id as i64,
    }
}
pub(crate) fn text_entity(id: u128, layer: LayerId, style: StyleId, x: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbText".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Text {
            text: format!("T{id}"),
            position: point(x, 20.0),
            style,
            height: 2.5,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
        draw_order: id as i64,
    }
}
/// ids:
/// * 1 — seed LINE on layer 0, base attributes;
/// * 2 — identical LINE (a default match);
/// * 3 — LINE on layer 1, otherwise identical;
/// * 4 — LINE on layer 0 with a different colour;
/// * 5 — LINE on layer 0 with a different lineweight;
/// * 6 — CIRCLE on layer 0, otherwise identical;
/// * 7 — LINE on layer 0 with a different linetype;
/// * 8 — LINE on layer 0 with a different transparency;
/// * 9/10 — two identical paper-space LINEs (layout 1);
/// * 11 — paper-space CIRCLE;
/// * 12/13 — two TEXT objects on layer 0 with different text styles;
/// * 14 — LINE on layer 0 with a different linetype scale.
///
/// Layer 1 additionally carries a plot-style name, so with the `layer` toggle
/// off the `plot style` dimension can distinguish it from layer 0.
pub(crate) fn similar_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.set_layer_attributes(
        LayerId(1),
        LayerAttributes {
            plot_style: Some("Monochrome.ctb".into()),
            ..LayerAttributes::default()
        },
    )
    .unwrap();
    for (id, name) in [(StyleId(1), "NOTE"), (StyleId(2), "TITLE")] {
        b.insert_style(Style {
            id,
            name: name.into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    }
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Sheet1".into(),
        viewports: Vec::new(),
    })
    .unwrap();

    let paper = SpaceId::Paper(LayoutId(1));
    for (entity, attributes) in [
        (
            line_entity(1, LayerId(0), SpaceId::Model, 0.0),
            base_attributes(),
        ),
        (
            line_entity(2, LayerId(0), SpaceId::Model, 1.0),
            base_attributes(),
        ),
        (
            line_entity(3, LayerId(1), SpaceId::Model, 2.0),
            base_attributes(),
        ),
        (
            line_entity(4, LayerId(0), SpaceId::Model, 3.0),
            EntityRenderAttributes {
                clip: None,
                color: EntityColor::Explicit([0, 0, 255]),
                ..base_attributes()
            },
        ),
        (
            line_entity(5, LayerId(0), SpaceId::Model, 4.0),
            EntityRenderAttributes {
                clip: None,
                lineweight: EntityLineWeight::Explicit(0.70),
                ..base_attributes()
            },
        ),
        (
            circle_entity(6, LayerId(0), SpaceId::Model),
            base_attributes(),
        ),
        (
            line_entity(7, LayerId(0), SpaceId::Model, 5.0),
            EntityRenderAttributes {
                clip: None,
                linetype: EntityLineType::Explicit {
                    name: "CONTINUOUS".into(),
                    pattern: LinetypePattern::continuous(),
                    scale: 1.0,
                },
                ..base_attributes()
            },
        ),
        (
            line_entity(8, LayerId(0), SpaceId::Model, 6.0),
            EntityRenderAttributes {
                clip: None,
                transparency: EntityTransparency::ByLayer,
                ..base_attributes()
            },
        ),
        (
            line_entity(9, LayerId(0), paper.clone(), 0.0),
            base_attributes(),
        ),
        (
            line_entity(10, LayerId(0), paper.clone(), 1.0),
            base_attributes(),
        ),
        (circle_entity(11, LayerId(0), paper), base_attributes()),
        (
            text_entity(12, LayerId(0), StyleId(1), 0.0),
            base_attributes(),
        ),
        (
            text_entity(13, LayerId(0), StyleId(2), 20.0),
            base_attributes(),
        ),
        (
            line_entity(14, LayerId(0), SpaceId::Model, 7.0),
            EntityRenderAttributes {
                clip: None,
                linetype_scale: 2.0,
                ..base_attributes()
            },
        ),
    ] {
        let id = entity.id;
        b.insert_entity(entity).unwrap();
        b.set_entity_render_attributes(id, attributes).unwrap();
    }

    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([7u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}
pub(crate) fn select(app: &mut Application, session: &mut SessionState, id: u128) {
    execute(
        app,
        session,
        CommandId::Select,
        CommandPayload::Selection(vec![model_ref(EntityId(id))]),
    )
    .expect("SELECT stores the seed");
}
pub(crate) fn settings_payload(settings: SelectSimilarSettings) -> CommandPayload {
    CommandPayload::SelectionTool(Box::new(SelectionToolPayload::SelectSimilar(settings)))
}
pub(crate) fn selected_ids(session: &SessionState) -> Vec<u128> {
    let mut ids: Vec<u128> = session
        .selection
        .refs()
        .iter()
        .map(|reference| reference.entity.0)
        .collect();
    ids.sort_unstable();
    ids
}
#[test]
pub(crate) fn adding_similar_objects_keeps_the_selection_and_is_read_only() {
    let (mut app, mut session, lines, circle) = two_lines_and_a_circle();
    execute(
        &mut app,
        &mut session,
        CommandId::Select,
        CommandPayload::Selection(vec![model_ref(lines[0])]),
    )
    .expect("SELECT accepts one line");

    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SelectSimilar,
        CommandPayload::None,
    )
    .expect("SELECTSIMILAR runs");

    assert_eq!(session.selection.len(), 2, "the other LINE is added");
    assert!(session.selection.contains(&model_ref(lines[0])));
    assert!(session.selection.contains(&model_ref(lines[1])));
    assert!(
        !session.selection.contains(&model_ref(circle)),
        "a CIRCLE is not similar to a LINE"
    );
    assert!(matches!(session.tool, ToolState::Selecting));
    assert!(outcome.objects.is_empty());
    assert!(outcome.changes.is_none());
    assert_eq!(outcome.diagnostics.len(), 2);
    let result = &outcome.diagnostics[0];
    assert_eq!(result.code, "selectsimilar.result");
    assert!(result.message.is_ascii());
    assert!(result.message.contains('1'));
    let settings = &outcome.diagnostics[1];
    assert_eq!(settings.code, "selectsimilar.settings");
    assert!(
        settings.message.contains("type, layer, name"),
        "the default set is type + layer + name: {}",
        settings.message
    );
    assert!(
        !settings.message.contains("color")
            && !settings.message.contains("transparency")
            && !settings.message.contains("linetype scale")
            && !settings.message.contains("plot style")
            && !settings.message.contains("object style"),
        "no other dimension is on by default: {}",
        settings.message
    );
    assert_eq!(undo_depth(&app), before_undo, "no undo entry");
    assert_eq!(revision(&app), before_revision, "no database revision bump");
}
#[test]
pub(crate) fn every_optional_similarity_dimension_is_independently_toggled() {
    type Toggle = fn(&mut SelectSimilarSettings);
    // Seed 1 is a LINE on layer 0 with the base attributes; the default set is
    // type + layer + name, so ids 1/2/4/5/7/8/14 (all layer-0 lines) match and
    // the layer-1 line and every non-line stay out.
    let cases: [(Toggle, Vec<u128>); 6] = [
        (|settings| settings.color = true, vec![1, 2, 5, 7, 8, 14]),
        (|settings| settings.linetype = true, vec![1, 2, 4, 5, 8, 14]),
        (
            |settings| settings.lineweight = true,
            vec![1, 2, 4, 7, 8, 14],
        ),
        // The linetype-scale dimension excludes the scale-2 line.
        (
            |settings| settings.linetype_scale = true,
            vec![1, 2, 4, 5, 7, 8],
        ),
        // Plot style is the effective layer's name: with the (masking) layer
        // toggle off, the layer-1 line is excluded because its layer carries a
        // plot-style name and layer 0 does not.
        (
            |settings| {
                settings.layer = false;
                settings.plot_style = true;
            },
            vec![1, 2, 4, 5, 7, 8, 14],
        ),
        // Name/Object style are not comparable for a LINE, so enabling Name
        // leaves the default match unchanged.
        (|settings| settings.name = true, vec![1, 2, 4, 5, 7, 8, 14]),
    ];

    for (toggle, expected) in cases {
        let (mut app, mut session) = similar_app();
        select(&mut app, &mut session, 1);
        let before_revision = revision(&app);
        let before_undo = undo_depth(&app);
        let mut settings = SelectSimilarSettings::default();
        toggle(&mut settings);
        execute(
            &mut app,
            &mut session,
            CommandId::SelectSimilar,
            settings_payload(settings),
        )
        .expect("SELECTSIMILAR runs with the subset");

        assert_eq!(selected_ids(&session), expected);
        assert_eq!(revision(&app), before_revision, "read-only");
        assert_eq!(undo_depth(&app), before_undo, "read-only");
    }
}

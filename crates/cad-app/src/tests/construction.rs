//! `CONSTRUCTION` command, profile exclusion and snapshot round-trip contracts.
//!
//! One `render_attributes.construction` flag per top-level model-space 2D
//! sketch curve/point: display/sketch metadata only, one revision/undo step, and
//! feature profile/profile-path builders skip construction rows.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, EntityRenderAttributes, Layer};

const LINE_A: u128 = 901;
const LINE_B: u128 = 902;
const LINE_C: u128 = 903;
const LINE_D: u128 = 904;
const TEXT: u128 = 910;
const SECTION_A: u128 = 921;
const SECTION_B: u128 = 922;

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line { start, end },
        draw_order: id as i64,
    }
}

fn rectangle(z: f64) -> Vec<DbEntity> {
    vec![
        line(LINE_A, p3(0.0, 0.0, z), p3(2.0, 0.0, z)),
        line(LINE_B, p3(2.0, 0.0, z), p3(2.0, 3.0, z)),
        line(LINE_C, p3(2.0, 3.0, z), p3(0.0, 3.0, z)),
        line(LINE_D, p3(0.0, 3.0, z), p3(0.0, 0.0, z)),
    ]
}

fn text_entity(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbText".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Text {
            text: "note".into(),
            position: p3(0.0, 0.0, 0.0),
            style: StyleId(0),
            height: 2.0,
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

fn square(id: u128, half: f64, z: f64) -> DbEntity {
    let points = vec![
        p3(-half, -half, z),
        p3(half, -half, z),
        p3(half, half, z),
        p3(-half, half, z),
    ];
    let count = points.len();
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPolyline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Polyline {
            points,
            bulges: vec![0.0; count],
            closed: true,
            width: 0.0,
        },
        draw_order: id as i64,
    }
}

fn app_with(entities: Vec<DbEntity>, construction: &[u128]) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    for id in construction {
        builder
            .set_entity_render_attributes(
                EntityId(*id),
                EntityRenderAttributes {
                    construction: true,
                    ..EntityRenderAttributes::default()
                },
            )
            .unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn ref_of(id: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn rectangle_refs() -> Vec<SelectionRef> {
    [LINE_A, LINE_B, LINE_C, LINE_D]
        .into_iter()
        .map(ref_of)
        .collect()
}

fn select(app: &mut Application, session: &mut SessionState, ids: &[u128]) {
    let refs: Vec<SelectionRef> = ids.iter().copied().map(ref_of).collect();
    app.execute(
        session,
        command(CommandId::Select, CommandPayload::Selection(refs)),
    )
    .expect("selection");
}

fn construction(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::Construction, CommandPayload::None),
    )
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn construction_of(app: &Application, id: u128) -> bool {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_render_attributes(EntityId(id))
        .construction
}

fn refusal_text(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

fn app_with_drawing(drawing: cad_db::DrawingDatabase) -> (Application, SessionState) {
    let document_id = DocumentId(1);
    let mut app = Application::new();
    app.workspace.documents.insert(
        document_id,
        Document {
            id: document_id,
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Temporary(1),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), document_id, [800.0, 600.0]),
    );
    let session = SessionState::new(document_id, AppMode::Work);
    (app, session)
}

#[test]
fn construction_toggles_the_selection_and_undo_restores_it() {
    let (mut app, mut session) = app_with(rectangle(0.0), &[]);
    select(&mut app, &mut session, &[LINE_A, LINE_B]);
    let before = revision(&app);
    let geometry_before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(LINE_A))
        .unwrap()
        .geometry
        .clone();
    let outcome = construction(&mut app, &mut session).expect("mark construction");
    assert_eq!(outcome.objects, vec![ObjectId(LINE_A), ObjectId(LINE_B)]);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        1
    );
    assert!(construction_of(&app, LINE_A));
    assert!(construction_of(&app, LINE_B));
    assert!(!construction_of(&app, LINE_C));
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(LINE_A))
            .unwrap()
            .geometry,
        geometry_before,
        "construction toggling never changes geometry"
    );
    assert_eq!(
        session.selection.refs().len(),
        2,
        "the selection stays as it was"
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "construction.toggled"));

    // A second toggle sees an all-construction selection and clears it.
    let outcome = construction(&mut app, &mut session).expect("clear construction");
    assert_eq!(outcome.objects, vec![ObjectId(LINE_A), ObjectId(LINE_B)]);
    assert_eq!(revision(&app), Revision(before.0 + 2));
    assert!(!construction_of(&app, LINE_A));
    assert!(!construction_of(&app, LINE_B));

    // One undo restores the previous state exactly.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(construction_of(&app, LINE_A));
    assert!(construction_of(&app, LINE_B));
}

#[test]
fn a_mixed_selection_becomes_uniform_construction_and_clears_together() {
    let (mut app, mut session) = app_with(rectangle(0.0), &[LINE_A]);
    select(&mut app, &mut session, &[LINE_A, LINE_B]);
    let outcome = construction(&mut app, &mut session).expect("normalize mixed");
    assert_eq!(
        outcome.objects,
        vec![ObjectId(LINE_B)],
        "only the non-construction row changes"
    );
    assert!(construction_of(&app, LINE_A));
    assert!(construction_of(&app, LINE_B));

    let outcome = construction(&mut app, &mut session).expect("clear both");
    assert_eq!(outcome.objects, vec![ObjectId(LINE_A), ObjectId(LINE_B)]);
    assert!(!construction_of(&app, LINE_A));
    assert!(!construction_of(&app, LINE_B));
}

#[test]
fn construction_refusals_are_named_and_write_nothing() {
    let (mut app, mut session) = app_with(
        vec![
            text_entity(TEXT),
            line(LINE_A, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        ],
        &[],
    );
    let before = revision(&app);
    let depth = app
        .history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0);

    // Empty selection.
    let error = refusal_text(construction(&mut app, &mut session).unwrap_err());
    assert!(
        error.starts_with("construction.selection_required:"),
        "{error}"
    );

    // A TEXT entity is not a sketch curve/point.
    session.selection.replace([ref_of(TEXT)]);
    let error = refusal_text(construction(&mut app, &mut session).unwrap_err());
    assert!(
        error.starts_with("construction.unsupported_entity:"),
        "{error}"
    );

    // Another document.
    session.selection.replace([SelectionRef {
        document: DocumentId(2),
        entity: EntityId(LINE_A),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = refusal_text(construction(&mut app, &mut session).unwrap_err());
    assert!(
        error.starts_with("construction.selection_changed:"),
        "{error}"
    );

    // Block-instance member path.
    session.selection.replace([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(LINE_A),
        instance: InstancePath(vec![EntityId(77)]),
        sub_element: None,
    }]);
    let error = refusal_text(construction(&mut app, &mut session).unwrap_err());
    assert!(
        error.starts_with("construction.not_addressable:"),
        "{error}"
    );

    // Sub-element ref.
    session.selection.replace([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(LINE_A),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: "face-0".into(),
            topology_revision: Revision(0),
        }),
    }]);
    let error = refusal_text(construction(&mut app, &mut session).unwrap_err());
    assert!(
        error.starts_with("construction.not_addressable:"),
        "{error}"
    );

    // Missing entity.
    session.selection.replace([ref_of(999)]);
    let error = refusal_text(construction(&mut app, &mut session).unwrap_err());
    assert!(
        error.starts_with("construction.selection_changed:"),
        "{error}"
    );

    assert_eq!(revision(&app), before, "a refusal writes nothing");
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        depth
    );
}

#[test]
fn a_construction_edge_is_excluded_from_the_extrude_profile() {
    let (mut app, mut session) = app_with(rectangle(0.0), &[LINE_A]);
    session
        .set_tool_parameter(ToolParameter::ExtrudeDistance, ToolValue::Number(5.0))
        .expect("distance");
    let before = revision(&app);
    assert!(
        !app.closed_profile_selection(DocumentId(1), &rectangle_refs()),
        "a construction edge breaks the closed loop"
    );
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::Extrude),
                CommandPayload::ProfileRefs(rectangle_refs()),
            ),
        )
        .unwrap_err();
    let error = refusal_text(error);
    assert!(
        error.contains("extrude.profile_not_closed"),
        "expected the existing not-closed refusal, got {error}"
    );
    assert_eq!(revision(&app), before, "the refusal writes nothing");
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        0
    );
}

#[test]
fn an_ordinary_profile_still_closes() {
    let (app, _session) = app_with(rectangle(0.0), &[]);
    assert!(app.closed_profile_selection(DocumentId(1), &rectangle_refs()));
}

#[test]
fn loft_skips_a_construction_section() {
    let (mut app, mut session) = app_with(
        vec![square(SECTION_A, 5.0, 0.0), square(SECTION_B, 3.0, 5.0)],
        &[SECTION_A],
    );
    let refs = vec![ref_of(SECTION_A), ref_of(SECTION_B)];
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::Loft),
                CommandPayload::ProfileRefs(refs),
            ),
        )
        .unwrap_err();
    let error = refusal_text(error);
    assert!(
        error.contains("loft.profile_count"),
        "a construction section is skipped, leaving one profile: {error}"
    );
}

#[test]
fn viewer_mode_refuses_the_construction_write() {
    let (mut app, mut session) = app_with(rectangle(0.0), &[]);
    select(&mut app, &mut session, &[LINE_A, LINE_B]);
    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    assert!(matches!(
        construction(&mut app, &mut session).unwrap_err(),
        CadError::PermissionDenied
    ));
    assert!(!construction_of(&app, LINE_A));
    assert!(!construction_of(&app, LINE_B));
}

#[test]
fn construction_survives_snapshot_reload_and_still_blocks_the_profile() {
    let (mut app, mut session) = app_with(rectangle(0.0), &[LINE_A]);
    select(&mut app, &mut session, &[LINE_A, LINE_B, LINE_C, LINE_D]);
    construction(&mut app, &mut session).expect("all construction");
    let document = &app.workspace.documents[&DocumentId(1)];
    let snapshot = document
        .drawing
        .snapshot(
            document.units.clone(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            document.drawing.revision(),
        )
        .expect("snapshot");
    assert!(snapshot.has_construction_geometry());
    let loaded = cad_db::DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    for id in [LINE_A, LINE_B, LINE_C, LINE_D] {
        assert!(loaded.entity_render_attributes(EntityId(id)).construction);
    }
    let (reloaded, _session) = app_with_drawing(loaded);
    assert!(
        !reloaded.closed_profile_selection(DocumentId(1), &rectangle_refs()),
        "the construction flags still exclude every edge after reload"
    );
}

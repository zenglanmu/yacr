#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn find_wipeout(app: &Application) -> Option<cad_db::DbEntity> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Mask { .. }))
        .cloned()
}
#[test]
pub(crate) fn wipeout_polyline_refuses_open_and_non_polyline_targets_without_writing() {
    let (mut app, mut session) = drawing_app();
    let open = execute(
        &mut app,
        &mut session,
        CommandId::CreatePolyline,
        CommandPayload::Points(vec![point(0.0, 0.0), point(4.0, 0.0), point(4.0, 3.0)]),
    )
    .unwrap()
    .objects[0]
        .0;
    let before = revision(&app);
    let message = match execute(
        &mut app,
        &mut session,
        CommandId::Wipeout,
        wipeout_payload(WipeoutPayload::Polyline {
            target: ref_of(open),
            erase: false,
        }),
    )
    .unwrap_err()
    {
        CadError::InvalidInput(message) | CadError::Unsupported(message) => message,
        other => panic!("expected a named refusal, got {other:?}"),
    };
    assert!(message.contains("wipeout.polyline_open"), "{message}");
    assert_eq!(revision(&app), before);

    let message = match execute(
        &mut app,
        &mut session,
        CommandId::Wipeout,
        wipeout_payload(WipeoutPayload::Polyline {
            target: ref_of(1),
            erase: false,
        }),
    )
    .unwrap_err()
    {
        CadError::InvalidInput(message) | CadError::Unsupported(message) => message,
        other => panic!("expected a named refusal, got {other:?}"),
    };
    assert!(
        message.contains("wipeout.polyline_not_polyline"),
        "{message}"
    );
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn wipeout_frames_are_display_state_and_leave_a_created_mask_untouched() {
    // The frame flag is drawing-wide display state, not entity data: a mask
    // created while frames are OFF stores exactly the same ring/inversion, and
    // the token survives the write unchanged.
    let (mut app, mut session) = drawing_app();
    execute(
        &mut app,
        &mut session,
        CommandId::Wipeout,
        wipeout_payload(WipeoutPayload::Frames(crate::WipeoutFrames::Off)),
    )
    .expect("Frames OFF");
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Wipeout,
        CommandPayload::Points(square()),
    )
    .expect("a mask is created with frames hidden");
    assert_eq!(revision(&app).0, before.0 + 1, "only the mask write bumps");
    assert_mask(&app, outcome.objects[0], &square());
    assert_eq!(
        session.drafting_extras.wipeout_frames(),
        crate::WipeoutFrames::Off,
        "creating a mask does not reset WIPEOUTFRAME"
    );
    // A mask carries no per-entity frame flag, so the display decision can only
    // come from the session token (the renderer wiring lives outside this crate).
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(outcome.objects[0].0))
        .expect("the mask");
    assert!(
        matches!(
            entity.geometry,
            SemanticGeometry::Mask {
                inverted: false,
                ..
            }
        ),
        "the stored mask is the only frame-related datum this crate owns"
    );
}
/// The current undo depth (0 when the drawing has no history yet).
pub(crate) fn wipeout_undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
#[test]
pub(crate) fn wipeout_refuses_another_utility_payload_and_keeps_the_frames_token() {
    // A Utility payload that is not WIPEOUT's own is refused by name before any
    // write, and the session frame token is untouched by the refusal.
    let (mut app, mut session) = drawing_app();
    session
        .drafting_extras
        .set_wipeout_frames(crate::WipeoutFrames::DisplayNotPlot);
    let before = revision(&app);
    let undo_before = wipeout_undo_depth(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::Wipeout,
        CommandPayload::Annotation(Box::new(AnnotationBatchPayload::Utility(Box::new(
            UtilityPayload::TextMask(crate::TextMaskOptions::default()),
        )))),
    )
    .unwrap_err();
    let CadError::InvalidInput(message) = err else {
        panic!("expected an InvalidInput refusal, got {err:?}");
    };
    assert!(message.contains("wipeout.payload"), "{message}");
    assert_eq!(revision(&app), before);
    assert_eq!(wipeout_undo_depth(&app), undo_before);
    assert_eq!(
        session.drafting_extras.wipeout_frames(),
        crate::WipeoutFrames::DisplayNotPlot,
        "a refused WIPEOUT never rewrites the frame token"
    );
}

// --- WIPEOUT hit-testing / selection (2026-11-16) ----------------------------
/// An otherwise **empty** drawing: the pick tests need a mask with no neighbour
/// geometry, so a hit can only be the mask itself.
pub(crate) fn empty_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([1u8; 32]),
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
/// A top-view camera and screen size that show the square mask `(0,0)-(10,10)`
/// at one world unit per pixel.
pub(crate) fn mask_view() -> (crate::camera::Camera, [f64; 2]) {
    let size = [800.0, 600.0];
    let camera = crate::camera::Camera {
        eye: p3(5.0, 5.0, 1000.0),
        target: p3(5.0, 5.0, 0.0),
        up: p3(0.0, 1.0, 0.0),
        projection: crate::camera::Projection::Orthographic { scale: 1.0 },
    };
    (camera, size)
}
/// Pick the mask at one world point through the same funnel a click uses.
pub(crate) fn pick_mask(app: &Application, world: Point3) -> Option<SelectionRef> {
    let (camera, size) = mask_view();
    let logical = camera
        .world_to_screen(world, size)
        .expect("the mask is on screen");
    crate::picking::pick_at_screen(
        &app.workspace.documents[&DocumentId(1)].drawing,
        DocumentId(1),
        &camera,
        logical,
        size,
        &cad_domain::TolerancePolicy::default(),
        cad_spatial::BackFacePolicy::Cull,
    )
    .expect("the pick runs")
    .hit
    .map(|hit| hit.source)
}
pub(crate) fn created_mask(app: &mut Application, session: &mut SessionState) -> EntityId {
    let outcome = execute(
        app,
        session,
        CommandId::Wipeout,
        CommandPayload::Points(square()),
    )
    .expect("WIPEOUT creates the mask");
    EntityId(outcome.objects[0].0)
}
#[test]
pub(crate) fn a_created_wipeout_is_pickable_on_its_boundary() {
    // The CPU pick catalogue carries masks and the precise stage tests the
    // closed boundary ring (`cad-spatial` `FAMILY_MASK`), so a click on the
    // boundary selects the wipeout — the mask is not a "display-only" object.
    let (mut app, mut session) = empty_app();
    let mask = created_mask(&mut app, &mut session);

    // A point on the bottom edge, one on the closing edge, and a vertex.
    for world in [point(5.0, 0.0), point(0.0, 5.0), point(10.0, 10.0)] {
        let hit = pick_mask(&app, world).expect("the mask boundary is pickable");
        assert_eq!(
            hit.entity, mask,
            "the mask itself is the hit, not a neighbour"
        );
        assert_eq!(hit.document, DocumentId(1));
        assert!(hit.instance.0.is_empty(), "a direct model-space entity");
        assert!(hit.sub_element.is_none());
    }

    // The interior has no analytic outline (a wipeout is picked by its frame or
    // edge, exactly like AutoCAD), so a click in the middle misses the mask and
    // resolves whatever is beneath — never a fabricated mask hit.
    let interior = pick_mask(&app, point(5.0, 5.0));
    assert!(
        interior.as_ref().is_none_or(|hit| hit.entity != mask),
        "a wipeout is not picked through its interior: {interior:?}"
    );
}
#[test]
pub(crate) fn a_selected_wipeout_is_erased_in_one_transaction_and_restored_by_undo() {
    let (mut app, mut session) = empty_app();
    let mask = created_mask(&mut app, &mut session);
    let reference = pick_mask(&app, point(5.0, 0.0)).expect("pickable");
    session.selection.replace([reference]);
    assert_eq!(session.selection.len(), 1);

    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::EraseEntities,
        CommandPayload::None,
    )
    .expect("ERASE removes the picked wipeout");
    let changes = outcome.changes.expect("a change set");
    assert_eq!(changes.after.0, before.0 + 1, "one revision bump");
    assert_eq!(changes.changes.len(), 1, "one transaction");
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(mask)
            .is_none(),
        "the mask really left the drawing"
    );

    // One undo restores exactly the same mask ring.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO restores the erase");
    assert_mask(&app, ObjectId(mask.0), &square());
}
#[test]
pub(crate) fn a_moved_wipeout_keeps_its_ring_shape_in_one_transaction() {
    // MOVE goes through `cad_db`'s geometry transform, which carries the mask
    // boundary; the ring keeps its shape and the frame/plot flag is unaffected.
    let (mut app, mut session) = empty_app();
    let mask = created_mask(&mut app, &mut session);
    let reference = SelectionRef {
        document: DocumentId(1),
        entity: mask,
        instance: cad_domain::InstancePath::default(),
        sub_element: None,
    };
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![reference],
            delta: p3(3.0, 4.0, 0.0),
        },
    )
    .expect("MOVE moves the mask");
    assert_eq!(
        outcome.changes.expect("a change set").changes.len(),
        1,
        "one transaction"
    );
    assert_eq!(revision(&app).0, before.0 + 1);
    let moved: Vec<Point3> = square()
        .iter()
        .map(|p| point(p.x + 3.0, p.y + 4.0))
        .collect();

    assert_mask(&app, ObjectId(mask.0), &moved);

    // The picking funnel follows the move: the old boundary point no longer hits
    // this mask, the new one does.
    assert!(pick_mask(&app, point(5.0, 0.0)).is_none_or(|hit| hit.entity != mask));
    assert_eq!(
        pick_mask(&app, point(8.0, 4.0)).map(|hit| hit.entity),
        Some(mask)
    );
}
#[test]
pub(crate) fn select_all_includes_a_wipeout_mask() {
    // SELECTALL reads the same pick catalogue as click/box, so the mask is part
    // of "everything" and is reported with its real entity id.
    let (mut app, mut session) = empty_app();
    let mask = created_mask(&mut app, &mut session);
    execute(
        &mut app,
        &mut session,
        CommandId::SelectAll,
        CommandPayload::None,
    )
    .expect("SELECTALL is admitted");
    assert_eq!(
        session
            .selection
            .refs()
            .iter()
            .filter(|reference| reference.entity == mask)
            .count(),
        1,
        "the wipeout appears exactly once in SELECTALL"
    );
}

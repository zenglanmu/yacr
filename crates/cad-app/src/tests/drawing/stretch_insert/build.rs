#![allow(unused_imports, unused_macros)]
use super::*;

/// Build a drawing with layer 0 plus the given blocks and entities.
pub(crate) fn build(
    entities: Vec<DbEntity>,
    blocks: Vec<BlockDefinition>,
) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for block in blocks {
        b.insert_block(block).unwrap();
    }
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([11u8; 32]),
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
/// A model-space or block-space entity.
pub(crate) fn ent_in(id: u128, space: SpaceId, geometry: SemanticGeometry, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry,
        draw_order: order,
    }
}
/// The two opposite corners of a crossing window, as the **canvas logical**
/// corners the payload expects, from the two world corners a test thinks in.
pub(crate) fn window(a: Point3, b: Point3) -> [[f64; 2]; 2] {
    let vp = Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]);
    let size = vp.logical_size;
    let to_logical = |world: Point3| {
        vp.camera
            .world_to_screen(world, size)
            .expect("finite world point")
    };
    [to_logical(a), to_logical(b)]
}
pub(crate) fn stretch(
    app: &mut Application,
    session: &mut SessionState,
    rect: [[f64; 2]; 2],
    base: Point3,
    delta: Point3,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::StretchEntities,
        CommandPayload::Stretch {
            rect_logical: rect,
            base,
            delta,
        },
    )
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn geometry_of(app: &Application, id: u128) -> SemanticGeometry {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .unwrap()
        .geometry
        .clone()
}
pub(crate) fn has_code(outcome: &CommandOutcome, code: &str) -> bool {
    outcome.diagnostics.iter().any(|d| d.code == code)
}
pub(crate) fn diagnostic_message(outcome: &CommandOutcome, code: &str) -> Option<String> {
    outcome
        .diagnostics
        .iter()
        .find(|d| d.code == code)
        .map(|d| d.message.clone())
}
/// The stored `(block, transform)` of the INSERT `id`.
pub(crate) fn insert_of(app: &Application, id: u128) -> (BlockId, Transform3) {
    match geometry_of(app, id) {
        SemanticGeometry::Insert {
            block, transform, ..
        } => (block, transform),
        other => panic!("expected an insert, got {other:?}"),
    }
}
/// The placement's translation column — the insertion point, read straight out of
/// the stored matrix so the assertion is about stored bits, not a re-derivation.
pub(crate) fn translation_column(transform: &Transform3) -> Point3 {
    Point3 {
        x: transform.matrix[0][3],
        y: transform.matrix[1][3],
        z: transform.matrix[2][3],
    }
}
/// The 3x4 linear part (plus the projection row) of the placement: what a rigid
/// move must copy bit-identically.
pub(crate) fn linear_part(transform: &Transform3) -> [[f64; 3]; 4] {
    let m = transform.matrix;
    [
        [m[0][0], m[0][1], m[0][2]],
        [m[1][0], m[1][1], m[1][2]],
        [m[2][0], m[2][1], m[2][2]],
        [m[3][0], m[3][1], m[3][2]],
    ]
}
/// A drawing with block 0 (one member LINE `(0,0)-(1,0)`) and one INSERT at
/// `(5, 5)` with the given placement. The displayed member spans `(5,5)-(6,5)`.
pub(crate) fn insert_app(placement: Transform3) -> (Application, SessionState) {
    let member = ent_in(
        100,
        SpaceId::Block(BlockId(0)),
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        0,
    );
    let insert = ent(
        1,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: placement,
            attributes: Vec::new(),
        },
        1,
    );
    build(
        vec![member, insert],
        vec![BlockDefinition {
            id: BlockId(0),
            entities: vec![EntityId(100)],
            dynamic_visibility: None,
        }],
    )
}
pub(crate) fn plain_insert_app() -> (Application, SessionState) {
    insert_app(Transform3::translation(p3(5.0, 5.0, 0.0)))
}
#[test]
pub(crate) fn stretch_insert_moves_rigidly_when_the_insertion_point_is_inside_the_window() {
    let (mut app, mut session) = plain_insert_app();
    let (block_before, transform_before) = insert_of(&app, 1);
    let member_before = geometry_of(&app, 100);
    let geometry_before = geometry_of(&app, 1);
    let before = revision(&app);

    // Window `(4.5,4.5)-(5.75,5.75)` holds the insertion point `(5,5)` but not the
    // member's far end `(6,5)`, so the reference is **partially** enclosed.
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(4.5, 4.5), point(5.75, 5.75)),
        point(0.0, 0.0),
        point(2.0, 3.0),
    )
    .unwrap();

    let (block_after, transform_after) = insert_of(&app, 1);
    assert_eq!(
        block_after, block_before,
        "the block reference is unchanged"
    );
    assert_eq!(
        translation_column(&transform_after),
        point(7.0, 8.0),
        "the insertion point lands on old + delta"
    );
    assert_eq!(
        linear_part(&transform_after),
        linear_part(&transform_before),
        "a rigid move copies the linear part bit-identically"
    );
    // The whole reference is one rigid translation: every point of the displayed
    // member is old + delta, and the block definition is untouched.
    assert_eq!(
        transform_after.apply_point(point(0.0, 0.0)),
        point(7.0, 8.0)
    );
    assert_eq!(
        transform_after.apply_point(point(1.0, 0.0)),
        point(8.0, 8.0)
    );
    assert_eq!(
        geometry_of(&app, 100),
        member_before,
        "block members are never rewritten by this path"
    );

    // One transaction, one update, one undo entry. STRETCH stages every kind with
    // `update_entity`, so the mask is GEOMETRY (not the MOVE-only TRANSFORM
    // fast-path mask) — the same shape a per-vertex stretch has.
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    let changes = outcome.changes.as_ref().expect("one committed transaction");
    assert_eq!(
        changes.changes,
        vec![cad_db::ObjectChange::Update(
            ObjectId(1),
            cad_db::ChangeMask::GEOMETRY
        )],
        "the reference moves by a single update_entity"
    );
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo entry");
    assert!(
        !has_code(&outcome, "drawing.stretch.insert_outside"),
        "{:?}",
        outcome.diagnostics
    );
    assert!(
        !has_code(&outcome, "drawing.stretch.not_stretchable"),
        "{:?}",
        outcome.diagnostics
    );

    // One undo restores the stored placement bit-exactly.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(geometry_of(&app, 1), geometry_before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn stretch_insert_with_the_insertion_point_outside_the_window_is_unchanged_and_named() {
    let (mut app, mut session) = plain_insert_app();
    let geometry_before = geometry_of(&app, 1);
    let member_before = geometry_of(&app, 100);
    let before = revision(&app);

    // The window overlaps the displayed member (`x` in `[5.5, 6.5]` meets the
    // member's `(5,5)-(6,5)`) but **not** the insertion point `(5,5)`.
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(5.5, 4.5), point(6.5, 5.5)),
        point(0.0, 0.0),
        point(1.0, 1.0),
    )
    .unwrap();

    assert!(
        outcome.changes.is_none(),
        "no transaction when nothing changes"
    );
    assert!(outcome.objects.is_empty(), "no entity changed");
    assert_eq!(revision(&app), before, "the revision is untouched");
    assert_eq!(undo_depth(&app), 0, "no history is recorded");
    assert_eq!(
        geometry_of(&app, 1),
        geometry_before,
        "the placement is bit-identical"
    );
    assert_eq!(
        geometry_of(&app, 100),
        member_before,
        "the block member is bit-identical"
    );

    let message =
        diagnostic_message(&outcome, "drawing.stretch.insert_outside").unwrap_or_else(|| {
            panic!(
                "expected the named insert diagnostic: {:?}",
                outcome.diagnostics
            )
        });
    assert!(
        message.contains("insertion point"),
        "the message names the precondition: {message}"
    );
    // The named reason replaces the generic move-only code for this kind: an
    // INSERT is not in the move-only list any more.
    assert!(
        !has_code(&outcome, "drawing.stretch.not_stretchable"),
        "{:?}",
        outcome.diagnostics
    );
    // The whole command still reports that nothing moved.
    assert!(
        has_code(&outcome, "drawing.stretch"),
        "{:?}",
        outcome.diagnostics
    );
}
#[test]
pub(crate) fn stretch_fully_enclosed_insert_still_moves_whole() {
    let (mut app, mut session) = plain_insert_app();
    let (_, transform_before) = insert_of(&app, 1);
    let before = revision(&app);

    // The window contains the whole displayed member and its bounds, so the
    // enclosure is Full and the ordinary whole-move path applies.
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(4.0, 4.0), point(7.0, 7.0)),
        point(0.0, 0.0),
        point(2.0, 3.0),
    )
    .unwrap();

    let (block_after, transform_after) = insert_of(&app, 1);
    assert_eq!(block_after, BlockId(0));
    assert_eq!(translation_column(&transform_after), point(7.0, 8.0));
    assert_eq!(
        linear_part(&transform_after),
        linear_part(&transform_before)
    );
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo entry");
    assert!(
        !has_code(&outcome, "drawing.stretch.insert_outside"),
        "{:?}",
        outcome.diagnostics
    );
}
/// A placement with a **30° rotation and a non-uniform scale** (×2 along the block
/// X axis, ×0.5 along the block Y axis): the displayed member runs from `(5,5)` to
/// `(5 + 2·cos30°, 5 + 2·sin30°)`.
pub(crate) fn rotated_scaled_placement() -> Transform3 {
    let angle = std::f64::consts::FRAC_PI_6;
    let (sin, cos) = angle.sin_cos();
    Transform3::from_basis(
        p3(2.0 * cos, 2.0 * sin, 0.0),
        p3(-0.5 * sin, 0.5 * cos, 0.0),
        p3(5.0, 5.0, 0.0),
    )
}

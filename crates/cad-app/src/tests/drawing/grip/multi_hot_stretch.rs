//! Multi-hot `GRIPSTRETCH` contracts: every hot handle moves by the same
//! displacement, addressed by its own `kind`/`index`, in one entity update per
//! affected entity and one transaction/undo, with the whole preflight before
//! any write.
//!
//! The coincident-vertex cases are the crux: a polyline can store two identical
//! points at different indices, so a position-based rule would silently move
//! the wrong (or both) vertices. The command is index-addressed and these tests
//! pin that an unselected twin stays bit-identical.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::grips::REASON_STALE_HANDLE;
use crate::GripStretchCommand;

const COINCIDENT_POLYLINE: u128 = 1;

fn multi_drag(
    entity: u128,
    kind: GripKind,
    index: u8,
    to: Point3,
    others: &[(u128, GripKind, u8)],
) -> CommandPayload {
    CommandPayload::GripStretch(Box::new(GripStretchCommand {
        id: grip_id(entity, kind, index),
        to,
        others: others
            .iter()
            .map(|(entity, kind, index)| grip_id(*entity, *kind, *index))
            .collect(),
    }))
}

/// A drawing with one polyline whose vertex 0 and vertex 2 store the same
/// position (and the same z), so an index bug is observable.
fn coincident_polyline_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(
        COINCIDENT_POLYLINE,
        SemanticGeometry::Polyline {
            points: vec![p3(1.0, 1.0, 0.5), p3(5.0, 0.0, 0.5), p3(1.0, 1.0, 0.5)],
            bulges: vec![0.0, 0.0, 0.0],
            closed: false,
            width: 0.0,
        },
        0,
    ))
    .unwrap();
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

#[test]
pub(crate) fn multi_hot_line_endpoints_move_by_one_displacement_in_one_undo() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let target = p3(LINE_START.x + 2.5, LINE_START.y - 1.25, LINE_START.z);
    // The same `to - dragged_handle` arithmetic the command applies, so the
    // other hot handle's exact f64 result is comparable without tolerance.
    let delta = p3(
        target.x - LINE_START.x,
        target.y - LINE_START.y,
        target.z - LINE_START.z,
    );
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        multi_drag(
            LINE,
            GripKind::Endpoint,
            0,
            target,
            &[(LINE, GripKind::Endpoint, 1)],
        ),
    )
    .unwrap();

    assert_eq!(outcome.objects, vec![ObjectId(LINE)]);
    assert_eq!(
        outcome.changes.as_ref().expect("a ChangeSet").changes.len(),
        1,
        "both hot handles of one entity are one entity update"
    );
    assert_eq!(
        revision_of(&app),
        Revision(revision.0 + 1),
        "one transaction"
    );
    assert_eq!(undo_depth(&app), 1, "one undo entry");

    let (start, end) = endpoints_of(&app, LINE);
    assert_eq!(start, target, "the dragged endpoint takes `to`");
    assert_eq!(
        end,
        p3(
            LINE_END.x + delta.x,
            LINE_END.y + delta.y,
            LINE_END.z + delta.z
        ),
        "the extra hot endpoint moves by the same displacement"
    );
    assert_eq!(
        endpoints_of(&app, PAPER_LINE),
        (p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        "an untouched entity keeps its exact bits"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(
        endpoints_of(&app, LINE),
        (LINE_START, LINE_END),
        "one Undo restores every moved hot handle exactly"
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
pub(crate) fn multi_hot_handles_across_entities_move_only_their_own_handles() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let target = p3(LINE_START.x - 3.0, LINE_START.y + 4.0, LINE_START.z);
    let delta = p3(
        target.x - LINE_START.x,
        target.y - LINE_START.y,
        target.z - LINE_START.z,
    );
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        multi_drag(
            LINE,
            GripKind::Endpoint,
            0,
            target,
            &[(POINT, GripKind::Point, 0)],
        ),
    )
    .unwrap();

    assert_eq!(
        outcome.objects,
        vec![ObjectId(LINE), ObjectId(POINT)],
        "one update per affected entity"
    );
    assert_eq!(
        outcome.changes.as_ref().expect("a ChangeSet").changes.len(),
        2,
        "two entities changed in one transaction"
    );
    assert_eq!(revision_of(&app), Revision(revision.0 + 1));
    assert_eq!(undo_depth(&app), 1, "one undo entry for both entities");

    let (start, end) = endpoints_of(&app, LINE);
    assert_eq!(start, target);
    assert_eq!(end, LINE_END, "the unselected endpoint is untouched");
    assert_eq!(
        position_of(&app, POINT),
        p3(
            POINT_AT.x + delta.x,
            POINT_AT.y + delta.y,
            POINT_AT.z + delta.z
        ),
        "the other hot entity's handle moves by the same displacement"
    );
    assert_eq!(
        endpoints_of(&app, PAPER_LINE),
        (p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0))
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(endpoints_of(&app, LINE), (LINE_START, LINE_END));
    assert_eq!(position_of(&app, POINT), POINT_AT);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
pub(crate) fn multi_hot_polyline_vertices_are_addressed_by_index_not_position() {
    let (mut app, mut session) = coincident_polyline_app();
    let revision = revision_of(&app);
    // Primary index 0 → (3, 4); extra hot index 1 → (5, 0) + (2, 3) = (7, 3).
    // Index 2 stores the same (1, 1, 0.5) as index 0 but is NOT hot: it must
    // stay bit-identical rather than being dragged by a position match.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        multi_drag(
            COINCIDENT_POLYLINE,
            GripKind::Vertex,
            0,
            p3(3.0, 4.0, 0.5),
            &[(COINCIDENT_POLYLINE, GripKind::Vertex, 1)],
        ),
    )
    .unwrap();

    assert_eq!(
        outcome.objects,
        vec![ObjectId(COINCIDENT_POLYLINE)],
        "one polyline stays one entity update"
    );
    assert_eq!(
        outcome.changes.as_ref().expect("a ChangeSet").changes.len(),
        1
    );
    assert_eq!(revision_of(&app), Revision(revision.0 + 1));
    assert_eq!(undo_depth(&app), 1);

    let (points, bulges, closed) = polyline_parts(&app, COINCIDENT_POLYLINE);
    assert_eq!(points[0], p3(3.0, 4.0, 0.5), "the dragged index 0");
    assert_eq!(points[1], p3(7.0, 3.0, 0.5), "the extra hot index 1");
    assert_eq!(
        points[2],
        p3(1.0, 1.0, 0.5),
        "the coincident unselected index 2 is untouched"
    );
    assert_eq!(bulges, vec![0.0, 0.0, 0.0], "bulges are copied verbatim");
    assert!(!closed);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let (restored, _, _) = polyline_parts(&app, COINCIDENT_POLYLINE);
    assert_eq!(
        restored,
        vec![p3(1.0, 1.0, 0.5), p3(5.0, 0.0, 0.5), p3(1.0, 1.0, 0.5)]
    );
}

#[test]
pub(crate) fn a_single_hot_coincident_vertex_does_not_drag_its_twin() {
    let (mut app, mut session) = coincident_polyline_app();
    execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        multi_drag(
            COINCIDENT_POLYLINE,
            GripKind::Vertex,
            0,
            p3(3.0, 4.0, 0.5),
            &[],
        ),
    )
    .unwrap();
    let (points, _, _) = polyline_parts(&app, COINCIDENT_POLYLINE);
    assert_eq!(points[0], p3(3.0, 4.0, 0.5));
    assert_eq!(points[1], p3(5.0, 0.0, 0.5));
    assert_eq!(
        points[2],
        p3(1.0, 1.0, 0.5),
        "a stored twin at index 2 is not selected by position"
    );
}

#[test]
pub(crate) fn duplicate_or_primary_extra_ids_are_applied_once() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let target = p3(LINE_START.x + 1.0, LINE_START.y + 2.0, LINE_START.z);
    let delta = p3(
        target.x - LINE_START.x,
        target.y - LINE_START.y,
        target.z - LINE_START.z,
    );
    execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        multi_drag(
            LINE,
            GripKind::Endpoint,
            0,
            target,
            &[
                (LINE, GripKind::Endpoint, 0),
                (LINE, GripKind::Endpoint, 1),
                (LINE, GripKind::Endpoint, 1),
            ],
        ),
    )
    .unwrap();
    let (start, end) = endpoints_of(&app, LINE);
    assert_eq!(start, target);
    assert_eq!(
        end,
        p3(
            LINE_END.x + delta.x,
            LINE_END.y + delta.y,
            LINE_END.z + delta.z
        ),
        "a duplicated extra id moves the endpoint by one displacement only"
    );
    assert_eq!(
        revision_of(&app),
        Revision(revision.0 + 1),
        "still one transaction"
    );
    assert_eq!(undo_depth(&app), 1, "still one undo entry");
}

#[test]
pub(crate) fn a_stale_extra_hot_handle_refuses_the_whole_stretch_and_writes_nothing() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let undo = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        multi_drag(
            LINE,
            GripKind::Endpoint,
            0,
            p3(1.0, 1.0, 0.0),
            &[(POLYLINE, GripKind::Vertex, 99)],
        ),
    )
    .unwrap_err();
    refused(error, REASON_STALE_HANDLE, false);
    assert_untouched(&app, revision, undo);
    assert_eq!(
        endpoints_of(&app, LINE),
        (LINE_START, LINE_END),
        "the primary handle is not written when an extra handle is stale"
    );
    assert_eq!(
        polyline_parts(&app, POLYLINE).0,
        vec![p3(0.0, 0.0, 1.0), p3(10.0, 0.0, 1.0), p3(10.0, 5.0, 1.0)],
        "the other entity is untouched too"
    );
}

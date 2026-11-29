#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn boundary_set_narrows_the_search_and_replaces_the_whole_drawing_default() {
    // Outer 0..10 (id 1) with an inner 3..7 (id 2); the seed sits in the annulus.
    let (mut app, mut session) = boundary_app(vec![
        (1, square(1, 0.0, 10.0, 0.0).1),
        (2, square(2, 3.0, 7.0, 0.0).1),
    ]);
    // The default boundary set is the whole drawing: outer loop + island.
    let outcome = run_boundary(&mut app, &mut session, p3(1.0, 1.0, 0.0)).unwrap();
    assert_eq!(outcome.objects.len(), 2);

    // Narrowing the set to the outer entity alone drops the island: the island is
    // outside the set, not silently ignored geometry inside it.
    let outer_only = BoundaryOptions {
        boundary_set: Some(vec![model_ref(DocumentId(1), EntityId(1))]),
        island_detection: true,
    };
    let outcome = run_boundary_with(
        &mut app,
        &mut session,
        p3(1.0, 1.0, 0.0),
        outer_only.clone(),
    )
    .unwrap();
    assert_eq!(outcome.objects.len(), 1, "the set holds one candidate");
    let created = diagnostic_message(&outcome, "boundary.created");
    assert!(created.contains("named 1-entity boundary set"), "{created}");

    // A set that does not contain the seed cannot silently widen: it is the
    // shared no-boundary refusal.
    let inner_only = BoundaryOptions {
        boundary_set: Some(vec![model_ref(DocumentId(1), EntityId(2))]),
        island_detection: true,
    };
    assert_refused_with(
        &mut app,
        &mut session,
        p3(1.0, 1.0, 0.0),
        inner_only,
        "boundary.boundary_not_found",
    );
}
#[test]
pub(crate) fn an_invalid_boundary_set_is_a_named_refusal_that_writes_nothing() {
    let (mut app, mut session) = boundary_app(vec![
        (1, square(1, 0.0, 10.0, 0.0).1),
        (
            2,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(5.0, 5.0, 0.0),
            },
        ),
    ]);
    // An empty set is refused, never widened back to the whole drawing.
    assert_refused_with(
        &mut app,
        &mut session,
        p3(1.0, 1.0, 0.0),
        BoundaryOptions {
            boundary_set: Some(Vec::new()),
            island_detection: true,
        },
        "boundary.set_empty",
    );
    // An open LINE is not a closed candidate.
    assert_refused_with(
        &mut app,
        &mut session,
        p3(1.0, 1.0, 0.0),
        BoundaryOptions {
            boundary_set: Some(vec![model_ref(DocumentId(1), EntityId(2))]),
            island_detection: true,
        },
        "boundary.set_not_candidate",
    );
    // A ref that is not in the drawing is refused by name too.
    assert_refused_with(
        &mut app,
        &mut session,
        p3(1.0, 1.0, 0.0),
        BoundaryOptions {
            boundary_set: Some(vec![model_ref(DocumentId(1), EntityId(99))]),
            island_detection: true,
        },
        "boundary.set_not_candidate",
    );
    // A block-instance member / sub-element ref is not directly addressable.
    assert_refused_with(
        &mut app,
        &mut session,
        p3(1.0, 1.0, 0.0),
        BoundaryOptions {
            boundary_set: Some(vec![SelectionRef {
                document: DocumentId(1),
                entity: EntityId(1),
                instance: InstancePath(vec![EntityId(1)]),
                sub_element: None,
            }]),
            island_detection: true,
        },
        "boundary.set_not_candidate",
    );
}

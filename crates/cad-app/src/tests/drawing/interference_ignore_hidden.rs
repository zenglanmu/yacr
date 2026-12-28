//! `INTERFERENCECHECK [IGNOREHIDDEN]`: the optional hidden-filter keyword.
//! Bare `INTERFERENCECHECK` keeps the original unfiltered collection, explicit
//! selection order and error precedence; `ignore_hidden: true` drops validated
//! body/mesh rows whose layer is not visible or that the session
//! `hidden_entities` set names, then applies the 2..=8 limit to the survivors.

#![allow(unused_imports, unused_macros)]
use super::interference::{app_with, exact_body, run, select, with_modeler, Answer, Call};
use super::*;
use crate::tests::inquiry::app_from_builder;

fn bare() -> CommandPayload {
    CommandPayload::InterferenceCheck {
        ignore_hidden: false,
    }
}

fn ignore() -> CommandPayload {
    CommandPayload::InterferenceCheck {
        ignore_hidden: true,
    }
}

fn on_layer(mut entity: DbEntity, layer: u128) -> DbEntity {
    entity.layer = LayerId(layer);
    entity
}

fn reference(document: u128, entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(document),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn hide(session: &mut SessionState, entity: u128) {
    assert!(
        session.hidden_entities.insert(reference(1, entity)),
        "entity {entity} was not hidden yet"
    );
}

/// A drawing with a visible layer 0 and a hidden layer 1.
fn app_with_hidden_layer(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "HIDDEN".into(),
            visible: false,
        })
        .unwrap();
    builder
        .insert_layout(cad_db::Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn report(outcome: &CommandOutcome) -> Vec<(String, String, Option<u128>)> {
    outcome
        .diagnostics
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.code.clone(),
                diagnostic.message.clone(),
                diagnostic.object.map(|object| object.0),
            )
        })
        .collect()
}

fn codes(outcome: &CommandOutcome) -> Vec<&str> {
    outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect()
}

// ---- automatic collection ------------------------------------------------

#[test]
fn auto_bare_keeps_hidden_layer_rows_and_ignorehidden_skips_them() {
    let (mut app, mut session) = app_with_hidden_layer(vec![
        exact_body(10, p3(0.0, 0.0, 0.0), p3(1.0, 1.0, 1.0)),
        exact_body(20, p3(0.5, 0.5, 0.5), p3(1.5, 1.5, 1.5)),
        on_layer(
            exact_body(30, p3(0.25, 0.25, 0.25), p3(1.25, 1.25, 1.25)),
            1,
        ),
    ]);
    with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[]);
    let bare_outcome = run(&mut app, &mut session, bare()).expect("bare INTERFERENCECHECK");
    assert_eq!(
        bare_outcome.objects,
        vec![ObjectId(10), ObjectId(20), ObjectId(30)],
        "the bare command still auto-collects the hidden-layer body"
    );
    assert_eq!(
        codes(&bare_outcome),
        vec![
            "interference.bounds",
            "interference.bounds",
            "interference.bounds",
            "interference.volume",
            "interference.volume",
            "interference.volume",
        ],
        "the bare command checks all three bodies pairwise"
    );

    // `IGNOREHIDDEN` skips the hidden-layer body after sorting: only 10 and 20
    // remain, and the report is exactly the one the two visible bodies get.
    select(&mut session, &[]);
    let filtered = run(&mut app, &mut session, ignore()).expect("IGNOREHIDDEN");
    assert_eq!(filtered.objects, vec![ObjectId(10), ObjectId(20)]);
    assert_eq!(
        codes(&filtered),
        vec![
            "interference.bounds",
            "interference.bounds",
            "interference.volume",
        ]
    );
    select(&mut session, &[10, 20]);
    let control = run(&mut app, &mut session, bare()).expect("two visible bodies");
    assert_eq!(filtered.objects, control.objects);
    assert_eq!(
        report(&filtered),
        report(&control),
        "IGNOREHIDDEN's surviving pair matches the unfiltered two-body report"
    );
}

#[test]
fn auto_ignorehidden_with_one_visible_body_is_the_old_arity_refusal() {
    let (mut app, mut session) = app_with_hidden_layer(vec![
        exact_body(10, p3(0.0, 0.0, 0.0), p3(1.0, 1.0, 1.0)),
        on_layer(
            exact_body(20, p3(0.5, 0.5, 0.5), p3(1.5, 1.5, 1.5)),
            1,
        ),
    ]);
    let calls = with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[]);
    let revision_before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.can_undo(&DocumentId(1));
    let error = run(&mut app, &mut session, ignore()).expect_err("one surviving body");
    let text = format!("{error}");
    assert!(text.contains("interference.selection"), "{text}");
    assert!(
        text.contains("needs between 2 and 8 selected bodies or meshes"),
        "{text}"
    );
    assert!(text.contains("got 1"), "{text}");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        revision_before,
        "the refused filtered arity never touches the drawing"
    );
    assert_eq!(undo_before, app.can_undo(&DocumentId(1)));
    assert!(
        calls.lock().expect("call log").is_empty(),
        "the filtered arity is refused before the kernel"
    );

    // The bare command still checks the same two-body drawing.
    select(&mut session, &[]);
    let bare_outcome = run(&mut app, &mut session, bare()).expect("bare keeps both");
    assert_eq!(bare_outcome.objects, vec![ObjectId(10), ObjectId(20)]);
}

#[test]
fn auto_ignorehidden_skips_session_hidden_entities() {
    let (mut app, mut session) = app_with(vec![
        exact_body(10, p3(0.0, 0.0, 0.0), p3(1.0, 1.0, 1.0)),
        exact_body(20, p3(0.5, 0.5, 0.5), p3(1.5, 1.5, 1.5)),
        exact_body(30, p3(0.25, 0.25, 0.25), p3(1.25, 1.25, 1.25)),
    ]);
    with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[]);
    let bare_outcome = run(&mut app, &mut session, bare()).expect("bare");
    assert_eq!(
        bare_outcome.objects,
        vec![ObjectId(10), ObjectId(20), ObjectId(30)],
        "a session-hidden body is still checked by the bare command"
    );

    hide(&mut session, 30);
    select(&mut session, &[]);
    let filtered = run(&mut app, &mut session, ignore()).expect("IGNOREHIDDEN");
    assert_eq!(filtered.objects, vec![ObjectId(10), ObjectId(20)]);
    assert_eq!(
        codes(&filtered),
        vec![
            "interference.bounds",
            "interference.bounds",
            "interference.volume",
        ]
    );

    // The same session-hidden body is skipped in an explicit selection too.
    select(&mut session, &[30, 20, 10]);
    let explicit = run(&mut app, &mut session, ignore()).expect("explicit IGNOREHIDDEN");
    assert_eq!(
        explicit.objects,
        vec![ObjectId(20), ObjectId(10)],
        "the filtered explicit selection keeps pick order"
    );
}

// ---- explicit selections -------------------------------------------------

#[test]
fn explicit_bare_keeps_all_three_and_ignorehidden_filters_the_hidden_row() {
    let (mut app, mut session) = app_with_hidden_layer(vec![
        exact_body(10, p3(0.0, 0.0, 0.0), p3(1.0, 1.0, 1.0)),
        exact_body(20, p3(0.5, 0.5, 0.5), p3(1.5, 1.5, 1.5)),
        on_layer(
            exact_body(30, p3(0.25, 0.25, 0.25), p3(1.25, 1.25, 1.25)),
            1,
        ),
    ]);
    with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[20, 10, 30]);
    let bare_outcome = run(&mut app, &mut session, bare()).expect("bare explicit");
    assert_eq!(
        bare_outcome.objects,
        vec![ObjectId(20), ObjectId(10), ObjectId(30)],
        "the bare command keeps the pick order and the hidden body"
    );

    select(&mut session, &[20, 10, 30]);
    let filtered = run(&mut app, &mut session, ignore()).expect("IGNOREHIDDEN explicit");
    assert_eq!(filtered.objects, vec![ObjectId(20), ObjectId(10)]);
    assert_eq!(
        codes(&filtered),
        vec![
            "interference.bounds",
            "interference.bounds",
            "interference.volume",
            "interference.volume",
        ],
        "two bounds rows then pairs (20, 10)"
    );
}

#[test]
fn explicit_one_visible_and_one_hidden_is_arity_refused_after_filtering() {
    let (mut app, mut session) = app_with_hidden_layer(vec![
        exact_body(10, p3(0.0, 0.0, 0.0), p3(1.0, 1.0, 1.0)),
        on_layer(
            exact_body(30, p3(0.25, 0.25, 0.25), p3(1.25, 1.25, 1.25)),
            1,
        ),
    ]);
    let calls = with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[10, 30]);
    let revision_before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.can_undo(&DocumentId(1));
    let entity_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    let error = run(&mut app, &mut session, ignore()).expect_err("one visible body");
    let text = format!("{error}");
    assert!(text.contains("interference.selection"), "{text}");
    assert!(text.contains("got 1"), "{text}");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        revision_before
    );
    assert_eq!(undo_before, app.can_undo(&DocumentId(1)));
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        entity_count
    );
    assert!(calls.lock().expect("call log").is_empty());

    // The bare command accepts the same two picked rows, hidden or not.
    select(&mut session, &[10, 30]);
    let bare_outcome = run(&mut app, &mut session, bare()).expect("bare two rows");
    assert_eq!(bare_outcome.objects, vec![ObjectId(10), ObjectId(30)]);
}

// ---- old validation errors keep precedence -------------------------------

#[test]
fn hidden_non_body_and_bad_references_keep_the_old_errors_with_ignorehidden() {
    let (mut app, mut session) = app_with_hidden_layer(vec![
        exact_body(10, p3(0.0, 0.0, 0.0), p3(1.0, 1.0, 1.0)),
        exact_body(20, p3(0.5, 0.5, 0.5), p3(1.5, 1.5, 1.5)),
        on_layer(
            exact_body(30, p3(0.25, 0.25, 0.25), p3(1.25, 1.25, 1.25)),
            1,
        ),
        on_layer(
            ent(
                40,
                SemanticGeometry::Line {
                    start: p3(0.0, 0.0, 0.0),
                    end: p3(1.0, 0.0, 0.0),
                },
                40,
            ),
            1,
        ),
    ]);
    let calls = with_modeler(&mut app, Answer::Overlap);
    let revision_before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let entity_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();

    // A hidden LINE is still validated before any hidden filter: not_solid.
    select(&mut session, &[10, 20, 40]);
    let error = run(&mut app, &mut session, ignore()).expect_err("hidden LINE");
    let text = format!("{error}");
    assert!(text.contains("interference.not_solid"), "{text}");

    // A foreign reference is refused before filtering.
    session.selection.replace(vec![
        reference(1, 10),
        reference(1, 30),
        reference(2, 20),
    ]);
    let error = run(&mut app, &mut session, ignore()).expect_err("foreign ref");
    let text = format!("{error}");
    assert!(text.contains("interference.foreign_document"), "{text}");

    // A missing reference is refused before filtering.
    select(&mut session, &[10, 30, 999]);
    let error = run(&mut app, &mut session, ignore()).expect_err("missing ref");
    let text = format!("{error}");
    assert!(text.contains("interference.missing"), "{text}");

    // A non-addressable instance path is refused before filtering.
    session.selection.replace(vec![
        reference(1, 10),
        reference(1, 30),
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(20),
            instance: InstancePath(vec![EntityId(1)]),
            sub_element: None,
        },
    ]);
    let error = run(&mut app, &mut session, ignore()).expect_err("not addressable");
    let text = format!("{error}");
    assert!(text.contains("interference.not_addressable"), "{text}");

    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        revision_before,
        "none of the old validation refusals wrote the drawing"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        entity_count
    );
    assert!(
        calls.lock().expect("call log").is_empty(),
        "no validation refusal reached the kernel"
    );
}

#[test]
fn the_arity_limit_is_checked_on_the_filtered_rows() {
    // Nine selected bodies with two hidden-layer rows: seven survive and are
    // checked; the bare form still refuses nine.
    let mut entities = Vec::new();
    for id in 10..=18u128 {
        let body = exact_body(
            id,
            p3(id as f64 * 2.0, 0.0, 0.0),
            p3(id as f64 * 2.0 + 1.0, 1.0, 1.0),
        );
        entities.push(if id == 17 || id == 18 {
            on_layer(body, 1)
        } else {
            body
        });
    }
    let (mut app, mut session) = app_with_hidden_layer(entities);
    with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &(10..=18).collect::<Vec<u128>>());
    let error = run(&mut app, &mut session, bare()).expect_err("nine selected rows");
    let text = format!("{error}");
    assert!(text.contains("interference.selection"), "{text}");
    assert!(text.contains("got 9"), "{text}");

    select(&mut session, &(10..=18).collect::<Vec<u128>>());
    let filtered = run(&mut app, &mut session, ignore()).expect("seven visible rows");
    assert_eq!(
        filtered.objects,
        (10..=16u128).map(ObjectId).collect::<Vec<_>>(),
        "the two hidden-layer rows are filtered before the 2..=8 check"
    );
    let bounds = filtered
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "interference.bounds")
        .count();
    assert_eq!(bounds, 7, "one bounds row per surviving body");
    assert_eq!(
        filtered.changes, None,
        "the filtered check still writes nothing"
    );
}

// ---- read-only contract --------------------------------------------------

#[test]
fn ignorehidden_writes_nothing_and_adds_no_undo_entry() {
    let (mut app, mut session) = app_with_hidden_layer(vec![
        exact_body(10, p3(0.0, 0.0, 0.0), p3(1.0, 1.0, 1.0)),
        exact_body(20, p3(0.5, 0.5, 0.5), p3(1.5, 1.5, 1.5)),
        on_layer(
            exact_body(30, p3(0.25, 0.25, 0.25), p3(1.25, 1.25, 1.25)),
            1,
        ),
    ]);
    let calls = with_modeler(&mut app, Answer::Overlap);
    select(&mut session, &[10, 20, 30]);
    let revision_before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.can_undo(&DocumentId(1));
    let entity_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    let layer_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layers()
        .count();

    let outcome = run(&mut app, &mut session, ignore()).expect("IGNOREHIDDEN");
    assert!(outcome.changes.is_none(), "the filtered check writes nothing");
    assert!(outcome.measurement.is_none());
    assert!(outcome.point_report.is_none());
    assert_eq!(outcome.objects, vec![ObjectId(10), ObjectId(20)]);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        revision_before,
        "the revision does not move"
    );
    assert_eq!(undo_before, app.can_undo(&DocumentId(1)), "no undo entry");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        entity_count,
        "no temporary entity is inserted"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .layers()
            .count(),
        layer_count,
        "the hidden layer table is not edited"
    );
    assert_eq!(
        calls.lock().expect("call log").as_slice(),
        &[
            Call::Boolean(cad_kernel_adapter::BooleanOp::Intersect),
            Call::Mass { density: 1.0 }
        ],
        "one exact intersection for the single surviving overlapping pair"
    );
}

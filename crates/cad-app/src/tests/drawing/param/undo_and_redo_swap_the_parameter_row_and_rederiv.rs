#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn undo_and_redo_swap_the_parameter_row_and_rederive_the_geometry() {
    let (mut app, mut session) = param_app(vec![circle(1, 10.0)]);
    session.selection.replace([ref_of(1)]);
    create(&mut app, &mut session, "r", ParamKind::Length, 20.0);
    let seq = seq_of(&app, "r");
    bind(
        &mut app,
        &mut session,
        vec![("radius".into(), Expr::Ref(seq))],
    )
    .expect("bind");
    set_property(&mut app, &mut session, "param.r", "35").expect("value edit");
    assert_eq!(radius(&app, 1), 35.0);

    let undo_outcome = undo(&mut app, &mut session);
    assert_eq!(radius(&app, 1), 20.0, "undo restores the derived geometry");
    assert_eq!(
        stored_drawing(&app)
            .parameters()
            .get_by_name("r")
            .expect("the row exists")
            .expr,
        Expr::Num(20.0),
        "undo restores the parameter row"
    );
    assert!(undo_outcome.changes.is_some());

    let redo_outcome = redo(&mut app, &mut session);
    assert_eq!(radius(&app, 1), 35.0, "redo restores the edit");
    assert_eq!(
        stored_drawing(&app)
            .parameters()
            .get_by_name("r")
            .expect("the row exists")
            .expr,
        Expr::Num(35.0)
    );
    assert!(redo_outcome.changes.is_some());
}
#[test]
pub(crate) fn undo_and_redo_of_a_bind_restore_the_exact_pre_bind_geometry() {
    let (mut app, mut session) = param_app(vec![circle(1, 10.0)]);
    session.selection.replace([ref_of(1)]);
    create(&mut app, &mut session, "r", ParamKind::Length, 20.0);
    let seq = seq_of(&app, "r");
    bind(
        &mut app,
        &mut session,
        vec![("radius".into(), Expr::Ref(seq))],
    )
    .expect("bind");
    assert_eq!(radius(&app, 1), 20.0);
    assert!(stored_drawing(&app).param_bindings(EntityId(1)).is_some());

    // The top step is the bind, not the create: undo removes the binding and
    // restores the geometry it replaced exactly (ADR §4).
    undo(&mut app, &mut session);
    assert_eq!(radius(&app, 1), 10.0, "undo restores the pre-bind radius");
    assert!(
        stored_drawing(&app).param_bindings(EntityId(1)).is_none(),
        "undo removes the binding"
    );

    redo(&mut app, &mut session);
    assert_eq!(radius(&app, 1), 20.0, "redo restores the bound geometry");
    assert!(
        stored_drawing(&app).param_bindings(EntityId(1)).is_some(),
        "redo restores the binding"
    );
}
#[test]
pub(crate) fn a_parameter_edit_rewrites_exactly_the_bound_closure_once() {
    let (mut app, mut session) = param_app(vec![circle(1, 10.0), circle(2, 10.0), circle(3, 7.0)]);
    create(&mut app, &mut session, "r", ParamKind::Length, 20.0);
    let seq = seq_of(&app, "r");

    // Two of three circles bind the same parameter; the third stays independent.
    session.selection.replace([ref_of(1), ref_of(2)]);
    bind(
        &mut app,
        &mut session,
        vec![("radius".into(), Expr::Ref(seq))],
    )
    .expect("bind");
    assert_eq!(radius(&app, 1), 20.0);
    assert_eq!(radius(&app, 2), 20.0);
    assert_eq!(radius(&app, 3), 7.0);
    let independent = geometry(&app, 3);

    let outcome = set_property(&mut app, &mut session, "param.r", "30").expect("value edit");
    assert_eq!(
        outcome.objects,
        vec![ObjectId(1), ObjectId(2)],
        "exactly the bound elements are reported, once each, ascending"
    );
    assert_eq!(radius(&app, 1), 30.0);
    assert_eq!(radius(&app, 2), 30.0);
    assert_eq!(
        geometry(&app, 3),
        independent,
        "an unbound element is not touched"
    );
}
#[test]
pub(crate) fn a_locked_layer_refuses_bind_and_parameter_value_writes() {
    let (mut app, mut session) = param_app(vec![circle(1, 10.0)]);
    session.selection.replace([ref_of(1)]);
    create(&mut app, &mut session, "r", ParamKind::Length, 20.0);
    let r = seq_of(&app, "r");
    bind(
        &mut app,
        &mut session,
        vec![("radius".into(), Expr::Ref(r))],
    )
    .expect("bind");
    assert_eq!(radius(&app, 1), 20.0);
    // A second parameter lets the locked `Bind` be a real change.
    create(&mut app, &mut session, "q", ParamKind::Length, 5.0);
    let q = seq_of(&app, "q");

    lock_layer(&mut app, LayerId(0));

    // The parameter value cannot be committed because its derived geometry is a
    // write to a locked layer.
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = set_property(&mut app, &mut session, "param.r", "30").unwrap_err();
    assert!(
        format!("{error:?}").contains("layer.locked"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before, "nothing is written");
    assert_eq!(undo_depth(&app), depth, "no undo entry");
    assert_eq!(radius(&app, 1), 20.0);
    assert_eq!(
        stored_drawing(&app)
            .parameters()
            .get_by_name("r")
            .expect("the row exists")
            .expr,
        Expr::Num(20.0),
        "the table row is not partially written"
    );

    // Replacing the binding is a row write plus a derived geometry write; both
    // are refused while the layer is locked.
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = bind(
        &mut app,
        &mut session,
        vec![("radius".into(), Expr::Ref(q))],
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("layer.locked"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before, "nothing is written");
    assert_eq!(undo_depth(&app), depth, "no undo entry");
    assert_eq!(radius(&app, 1), 20.0);
    let drawing = stored_drawing(&app);
    let bindings = drawing
        .param_bindings(EntityId(1))
        .expect("the original binding is intact");
    assert!(
        bindings
            .get("radius")
            .is_some_and(|expr| *expr == Expr::Ref(r)),
        "the binding still names the original parameter"
    );
}
#[test]
pub(crate) fn deleting_a_referenced_parameter_is_refused() {
    let (mut app, mut session) = param_app(vec![circle(1, 10.0)]);
    session.selection.replace([ref_of(1)]);
    create(&mut app, &mut session, "r", ParamKind::Length, 20.0);
    let seq = seq_of(&app, "r");
    bind(
        &mut app,
        &mut session,
        vec![("radius".into(), Expr::Ref(seq))],
    )
    .expect("bind");

    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Delete { seq }),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.referenced"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before, "nothing is deleted");
    assert_eq!(undo_depth(&app), depth);
    assert!(stored_drawing(&app).parameters().get(seq).is_some());
}
#[test]
pub(crate) fn rename_keeps_the_reference_working() {
    let (mut app, mut session) = param_app(vec![circle(1, 10.0)]);
    session.selection.replace([ref_of(1)]);
    create(&mut app, &mut session, "r", ParamKind::Length, 20.0);
    let seq = seq_of(&app, "r");
    bind(
        &mut app,
        &mut session,
        vec![("radius".into(), Expr::Ref(seq))],
    )
    .expect("bind");

    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Rename {
            seq,
            name: "radius_param".into(),
        }),
    )
    .expect("rename");
    assert!(
        stored_drawing(&app).parameters().get_by_name("r").is_none(),
        "the old name is gone"
    );
    assert_eq!(seq_of(&app, "radius_param"), seq, "the sequence is stable");
    assert_eq!(radius(&app, 1), 20.0, "references address the sequence");
    // The property key follows the new name.
    set_property(&mut app, &mut session, "param.radius_param", "25").expect("edit by new name");
    assert_eq!(radius(&app, 1), 25.0);
}
#[test]
pub(crate) fn polyline_width_and_text_height_slots_update() {
    let (mut app, mut session) = param_app(vec![wide_polyline(1, 1.0), text(2, 2.0)]);
    create(&mut app, &mut session, "w", ParamKind::Length, 4.0);
    create(&mut app, &mut session, "h", ParamKind::Length, 3.0);
    let w = seq_of(&app, "w");
    let h = seq_of(&app, "h");

    session.selection.replace([ref_of(1)]);
    bind(&mut app, &mut session, vec![("width".into(), Expr::Ref(w))]).expect("polyline bind");
    match geometry(&app, 1) {
        SemanticGeometry::Polyline { width, .. } => assert_eq!(width, 4.0),
        other => panic!("expected a polyline, got {other:?}"),
    }

    session.selection.replace([ref_of(2)]);
    bind(
        &mut app,
        &mut session,
        vec![("height".into(), Expr::Ref(h))],
    )
    .expect("text bind");
    match geometry(&app, 2) {
        SemanticGeometry::Text { height, .. } => assert_eq!(height, 3.0),
        other => panic!("expected text, got {other:?}"),
    }
}
#[test]
pub(crate) fn binding_a_type_without_an_evaluator_is_refused() {
    let (mut app, mut session) = param_app(vec![(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
    )]);
    create(&mut app, &mut session, "r", ParamKind::Length, 20.0);
    let seq = seq_of(&app, "r");
    session.selection.replace([ref_of(1)]);

    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = bind(
        &mut app,
        &mut session,
        vec![("radius".into(), Expr::Ref(seq))],
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.no_evaluator"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);
    assert!(stored_drawing(&app).param_bindings(EntityId(1)).is_none());
}
#[test]
pub(crate) fn binding_an_unknown_slot_is_refused() {
    let (mut app, mut session) = param_app(vec![circle(1, 10.0)]);
    create(&mut app, &mut session, "r", ParamKind::Length, 20.0);
    let seq = seq_of(&app, "r");
    session.selection.replace([ref_of(1)]);

    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = bind(
        &mut app,
        &mut session,
        vec![("diameter".into(), Expr::Ref(seq))],
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.unknown_slot"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);
    assert!(stored_drawing(&app).param_bindings(EntityId(1)).is_none());
}
#[test]
pub(crate) fn an_unknown_parameter_name_is_refused() {
    let (mut app, mut session) = param_app(vec![circle(1, 10.0)]);
    session.selection.replace([ref_of(1)]);
    let before = revision(&app);

    let error = set_property(&mut app, &mut session, "param.nope", "1").unwrap_err();
    assert!(
        format!("{error:?}").contains("param.unknown_name"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

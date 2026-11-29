#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn undo_of_a_bind_restores_the_pre_bind_geometry() {
    // A radius-10 circle, a document parameter `r = 20`, no binding yet.
    let mut parameters = ParamTable::new();
    parameters
        .insert(row(7, "r", Expr::num(20.0)))
        .expect("row");
    let mut b = base(10.0);
    b.set_parameters(parameters).expect("parameters");
    let mut db = b.finish().expect("finish");
    let before = db.revision();

    // Forward bind: no explicit geometry, so it is re-derived from `r`.
    let bound = bindings("radius", Expr::reference(ParamSeq(7)));
    let forward = ParamBindingPatch {
        id: EntityId(1),
        before: None,
        after: Some(bound.clone()),
        before_geometry: Some(circle_geometry(10.0)),
        after_geometry: Some(circle_geometry(20.0)),
    };
    let outcome = db
        .apply_parametric_update("bind", TransactionId(1), &[], &[forward])
        .expect("bind");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(outcome.updated, vec![EntityId(1)]);
    assert_eq!(radius_of(&db), 20.0);

    // Undo: the binding is removed and the pre-bind geometry is installed
    // verbatim; the generic "unbind keeps last-good" rule must not win here.
    let undo = ParamBindingPatch {
        id: EntityId(1),
        before: Some(bound),
        after: None,
        before_geometry: Some(circle_geometry(20.0)),
        after_geometry: Some(circle_geometry(10.0)),
    };
    let undo_outcome = db
        .apply_parametric_update("undo bind", TransactionId(2), &[], &[undo])
        .expect("undo");
    assert_eq!(
        db.revision(),
        Revision(before.0 + 2),
        "one undo, one revision"
    );
    assert_eq!(radius_of(&db), 10.0, "the pre-bind radius is restored");
    assert_eq!(undo_outcome.updated, vec![EntityId(1)]);
    assert_eq!(
        undo_outcome.changes.changes,
        vec![ObjectChange::Update(ObjectId(1), ChangeMask::GEOMETRY)],
        "one ChangeSet entry for the restored geometry"
    );
    assert!(db.param_bindings(EntityId(1)).is_none());
}
#[test]
pub(crate) fn unbinding_forward_keeps_the_last_evaluated_geometry() {
    let mut db = bound_db();
    // Move the parameter so the last successful evaluation is radius 20.
    let patch = ParamPatch {
        seq: ParamSeq(7),
        before: Some(row(7, "r", Expr::num(10.0))),
        after: Some(row(7, "r", Expr::num(20.0))),
    };
    db.apply_parametric_update("grow", TransactionId(1), &[patch], &[])
        .expect("grow");
    assert_eq!(radius_of(&db), 20.0);
    let before = db.revision();

    // Forward unbind carries no after geometry, so the derived 20 stays.
    let unbind = ParamBindingPatch {
        id: EntityId(1),
        before: Some(bindings("radius", Expr::reference(ParamSeq(7)))),
        after: None,
        before_geometry: Some(circle_geometry(20.0)),
        after_geometry: None,
    };
    let outcome = db
        .apply_parametric_update("unbind", TransactionId(2), &[], &[unbind])
        .expect("unbind");
    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(radius_of(&db), 20.0, "last evaluated geometry is kept");
    assert!(outcome.updated.is_empty(), "no geometry was replaced");
}

// ---------------------------------------------------- static vs blocked ---
#[test]
pub(crate) fn a_dangling_binding_is_refused_not_downgraded_to_blocked() {
    let mut db = base(10.0).finish().expect("finish");
    let before = db.revision();
    let patch = ParamBindingPatch {
        id: EntityId(1),
        before: None,
        after: Some(bindings("radius", Expr::reference(ParamSeq(99)))),
        before_geometry: None,
        after_geometry: None,
    };
    let error = db
        .apply_parametric_update("dangling binding", TransactionId(1), &[], &[patch])
        .expect_err("a dangling binding is a static failure, not last-good geometry");
    assert!(
        format!("{error}").contains(PARAM_UNKNOWN_REFERENCE),
        "{error}"
    );
    assert_eq!(db.revision(), before);
    assert!(db.param_bindings(EntityId(1)).is_none());
}

// ---------------------------------------------------------- locked layer ---
pub(crate) fn lock_layer_zero(db: &mut DrawingDatabase) {
    db.set_layer_attributes(
        LayerId(0),
        LayerAttributes {
            locked: true,
            ..LayerAttributes::default()
        },
        TransactionId(99),
        "lock",
    )
    .expect("lock layer 0");
}
#[test]
pub(crate) fn a_geometry_write_on_a_locked_layer_is_refused() {
    let mut db = bound_db();
    lock_layer_zero(&mut db);
    let before = db.revision();
    let patch = ParamPatch {
        seq: ParamSeq(7),
        before: Some(row(7, "r", Expr::num(10.0))),
        after: Some(row(7, "r", Expr::num(20.0))),
    };
    let error = db
        .apply_parametric_update("grow", TransactionId(1), &[patch], &[])
        .expect_err("a locked layer refuses the geometry write");
    assert!(format!("{error}").contains("layer.locked"), "{error}");
    assert_eq!(db.revision(), before);
    assert_eq!(radius_of(&db), 10.0, "nothing was mutated");
    assert_eq!(
        db.parameters().get(ParamSeq(7)).expect("row").expr,
        Expr::num(10.0),
        "the table row was not written either"
    );
}
#[test]
pub(crate) fn a_binding_only_change_on_a_locked_layer_is_refused() {
    let mut db = bound_db();
    lock_layer_zero(&mut db);
    let before = db.revision();
    // The new binding evaluates to the same radius, so only the `params` block
    // changes — still a row modification.
    let patch = ParamBindingPatch {
        id: EntityId(1),
        before: Some(bindings("radius", Expr::reference(ParamSeq(7)))),
        after: Some(bindings("radius", Expr::num(10.0))),
        before_geometry: None,
        after_geometry: None,
    };
    let error = db
        .apply_parametric_update("rebind", TransactionId(1), &[], &[patch])
        .expect_err("a locked layer refuses the row write");
    assert!(format!("{error}").contains("layer.locked"), "{error}");
    assert_eq!(db.revision(), before);
    assert_eq!(
        db.param_bindings(EntityId(1)),
        Some(&bindings("radius", Expr::reference(ParamSeq(7)))),
        "the binding was not written"
    );
}

// ------------------------------------------------------ Insert + budgets ---
#[test]
pub(crate) fn a_binding_on_an_insert_is_refused_by_the_build() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .expect("layer");
    let mut entity = circle(1.0);
    entity.geometry = SemanticGeometry::Insert {
        block: cad_domain::BlockId(1),
        transform: cad_domain::Transform3::identity(),
        attributes: Vec::new(),
    };
    b.insert_entity(entity).expect("entity");
    b.set_param_bindings(EntityId(1), bindings("radius", Expr::num(1.0)))
        .expect("bindings");
    let error = b.finish().expect_err("Insert has no P0 slots");
    let message = format!("{error}");
    // The domain currently maps `cad:Insert` to a key with an empty slot table,
    // so the refusal is `param.unknown_slot`; once the mapping is dropped it is
    // `param.no_evaluator`. Either way the build must refuse.
    assert!(
        message.contains(cad_domain::param::PARAM_NO_EVALUATOR)
            || message.contains(PARAM_UNKNOWN_SLOT),
        "{error}"
    );
}
#[test]
pub(crate) fn an_over_budget_parameter_table_is_refused_on_encode_and_decode() {
    fn tree(nodes: u32) -> Expr {
        if nodes <= 1 {
            Expr::num(1.0)
        } else {
            Expr::binary(BinaryOp::Add, tree(nodes / 2), tree(nodes - 1 - nodes / 2))
        }
    }
    // 255 nodes (the per-expression budget) encode to roughly 5 KiB; enough rows
    // push the table past the 8 MiB budget.
    let expr = tree(255);
    let rows: Vec<Value> = (1..=1800)
        .map(|seq| {
            json!({
                "seq": seq,
                "name": format!("p{seq}"),
                "kind": "length",
                "expr": parameters::encode_expr(&expr),
            })
        })
        .collect();
    let mut tables = crate::snapshot::TableSnapshot::default();
    tables.set(TableKind::Parameters, rows.clone());
    let error = crate::snapshot::parameters::decode_parameters(&tables)
        .expect_err("an over-budget table is refused on decode");
    assert!(
        error
            .detail
            .contains(cad_domain::param::PARAM_BUDGET_EXCEEDED),
        "{}",
        error.detail
    );

    let mut table = ParamTable::new();
    for seq in 1..=1800u64 {
        table
            .insert(row(seq, &format!("p{seq}"), expr.clone()))
            .expect("row");
    }
    let mut b = base(10.0);
    b.set_parameters(table).expect("parameters");
    let db = b.finish().expect("the table itself is legal");
    let error = crate::snapshot::parameters::encode_parameters(&db)
        .expect_err("an over-budget table is refused on encode");
    assert!(
        error
            .detail
            .contains(cad_domain::param::PARAM_BUDGET_EXCEEDED),
        "{}",
        error.detail
    );
}

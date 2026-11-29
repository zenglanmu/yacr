#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn one_commit_is_one_revision_and_one_changeset() {
    let mut db = bound_db();
    let before = db.revision();
    let old = row(7, "r", Expr::num(10.0));
    let new = row(7, "r", Expr::num(20.0));
    let patch = ParamPatch {
        seq: ParamSeq(7),
        before: Some(old),
        after: Some(new),
    };

    let outcome = db
        .apply_parametric_update(
            "edit parameter",
            TransactionId(1),
            std::slice::from_ref(&patch),
            &[],
        )
        .expect("apply");

    assert_eq!(db.revision(), Revision(before.0 + 1));
    assert_eq!(outcome.changes.before, before);
    assert_eq!(outcome.changes.after, db.revision());
    assert_eq!(
        outcome.changes.changes,
        vec![ObjectChange::Update(ObjectId(1), ChangeMask::GEOMETRY)]
    );
    assert!(
        outcome
            .changes
            .scope
            .tables
            .contains(&TableKind::Parameters),
        "the table row changed"
    );
    assert!(
        outcome
            .changes
            .scope
            .shards
            .contains(&(ModelKey::ModelSpace, shard_of(1))),
        "the rewritten element row dirties its shard"
    );
    assert!(
        !outcome.changes.scope.header,
        "parameter identity is table-local: no header counter moved"
    );
    assert_eq!(outcome.updated, vec![EntityId(1)]);
    assert_eq!(outcome.evaluated, BTreeSet::from([EntityId(1)]));
    assert!(outcome.diagnostics.is_empty());
    assert_eq!(outcome.values.get(ParamSeq(7)).expect("value").value, 20.0);
    assert_eq!(radius_of(&db), 20.0, "the derived geometry was replaced");

    // A second identical apply changes nothing: same table, same geometry.
    let applied = db.clone();
    let again = db
        .apply_parametric_update("edit parameter", TransactionId(2), &[patch], &[])
        .expect("re-apply");
    assert_eq!(db.revision(), applied.revision(), "no content changed");
    assert!(again.changes.changes.is_empty());
}
#[test]
pub(crate) fn an_empty_batch_is_a_noop() {
    let mut db = bound_db();
    let before = db.revision();
    let outcome = db
        .apply_parametric_update("noop", TransactionId(1), &[], &[])
        .expect("apply");
    assert_eq!(db.revision(), before);
    assert!(outcome.changes.is_empty());
    assert!(outcome.changes.scope.is_empty());
    assert!(outcome.updated.is_empty());
    assert!(outcome.diagnostics.is_empty());
}
#[test]
pub(crate) fn a_noop_binding_patch_still_marks_its_shard() {
    let mut db = bound_db();
    let before = db.revision();
    let current = bindings("radius", Expr::reference(ParamSeq(7)));
    let patch = ParamBindingPatch {
        id: EntityId(1),
        before: Some(current.clone()),
        after: Some(current),
        before_geometry: None,
        after_geometry: None,
    };
    let outcome = db
        .apply_parametric_update("noop", TransactionId(1), &[], &[patch])
        .expect("apply");
    assert_eq!(db.revision(), before, "an unchanged patch stores nothing");
    assert!(outcome.changes.changes.is_empty());
    assert!(
        outcome
            .changes
            .scope
            .shards
            .contains(&(ModelKey::ModelSpace, shard_of(1))),
        "the addressed row must not be raw-copied on the next save"
    );
}
#[test]
pub(crate) fn a_geometry_failure_keeps_last_good_geometry_and_reports_blocked() {
    let mut db = base(10.0).finish().expect("finish");
    let before = db.revision();
    // A parameter edit and the binding that first uses it, in one batch.
    let param = ParamPatch {
        seq: ParamSeq(8),
        before: None,
        after: Some(row(8, "zero", Expr::num(0.0))),
    };
    let binding = ParamBindingPatch {
        id: EntityId(1),
        before: None,
        after: Some(bindings("radius", Expr::reference(ParamSeq(8)))),
        before_geometry: None,
        after_geometry: None,
    };

    let outcome = db
        .apply_parametric_update(
            "bind a degenerate radius",
            TransactionId(1),
            &[param],
            &[binding],
        )
        .expect("static validation passes; only the geometry is bad");

    assert_eq!(
        db.revision(),
        Revision(before.0 + 1),
        "the parameters commit"
    );
    assert_eq!(
        outcome.values.get(ParamSeq(8)).expect("value").value,
        0.0,
        "a legal zero is stored and evaluated"
    );
    assert!(outcome.updated.is_empty(), "no new geometry was written");
    assert_eq!(radius_of(&db), 10.0, "last-good geometry is preserved");
    assert_eq!(outcome.diagnostics.len(), 1);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.entity, Some(EntityId(1)));
    assert_eq!(diagnostic.code, cad_domain::param::PARAM_BLOCKED);
    assert!(
        diagnostic.detail.contains(PARAM_GEOMETRY_FAILED),
        "{}",
        diagnostic.detail
    );
    assert!(outcome.changes.changes.is_empty());
    assert!(
        outcome
            .changes
            .scope
            .shards
            .contains(&(ModelKey::ModelSpace, shard_of(1))),
        "the params block itself was written, so its shard is dirty"
    );
}
#[test]
pub(crate) fn an_unknown_slot_refuses_the_whole_batch() {
    let mut db = bound_db();
    let before = db.revision();
    let patch = ParamBindingPatch {
        id: EntityId(1),
        before: None,
        after: Some(bindings("diameter", Expr::reference(ParamSeq(7)))),
        before_geometry: None,
        after_geometry: None,
    };
    let error = db
        .apply_parametric_update("bad slot", TransactionId(1), &[], &[patch])
        .expect_err("unknown slot is a static failure");
    assert!(format!("{error}").contains(PARAM_UNKNOWN_SLOT), "{error}");
    assert_eq!(db.revision(), before);
    assert!(
        db.param_bindings(EntityId(1)).is_some(),
        "nothing was written"
    );
}
#[test]
pub(crate) fn a_dangling_reference_refuses_the_whole_batch() {
    let mut db = base(10.0).finish().expect("finish");
    let before = db.revision();
    let patch = ParamPatch {
        seq: ParamSeq(9),
        before: None,
        after: Some(row(9, "dangling", Expr::reference(ParamSeq(99)))),
    };
    let error = db
        .apply_parametric_update("dangling", TransactionId(1), &[patch], &[])
        .expect_err("a dangling reference is a static failure");
    assert!(
        format!("{error}").contains(PARAM_UNKNOWN_REFERENCE),
        "{error}"
    );
    assert_eq!(db.revision(), before);
    assert!(db.parameters().is_empty(), "no row was installed");
}
#[test]
pub(crate) fn a_cycle_refuses_the_whole_batch() {
    let mut db = base(10.0).finish().expect("finish");
    let before = db.revision();
    let a = ParamPatch {
        seq: ParamSeq(1),
        before: None,
        after: Some(row(1, "a", Expr::reference(ParamSeq(2)))),
    };
    let b = ParamPatch {
        seq: ParamSeq(2),
        before: None,
        after: Some(row(2, "b", Expr::reference(ParamSeq(1)))),
    };
    let error = db
        .apply_parametric_update("cycle", TransactionId(1), &[a, b], &[])
        .expect_err("a cycle is a static failure");
    assert!(
        format!("{error}").contains(cad_domain::param::PARAM_CYCLE),
        "{error}"
    );
    assert_eq!(db.revision(), before);
    assert!(db.parameters().is_empty());
}
#[test]
pub(crate) fn a_binding_patch_for_an_unknown_entity_is_refused() {
    let mut db = bound_db();
    let before = db.revision();
    let patch = ParamBindingPatch {
        id: EntityId(99),
        before: None,
        after: Some(bindings("radius", Expr::num(1.0))),
        before_geometry: None,
        after_geometry: None,
    };
    let error = db
        .apply_parametric_update("missing", TransactionId(1), &[], &[patch])
        .expect_err("the target must exist");
    assert!(
        format!("{error}").contains("param.target_missing"),
        "{error}"
    );
    assert_eq!(db.revision(), before);
}
#[test]
pub(crate) fn a_builder_binding_for_an_unknown_entity_is_refused() {
    let mut b = base(10.0);
    let error = b
        .set_param_bindings(EntityId(99), bindings("radius", Expr::num(1.0)))
        .expect_err("the target must exist");
    assert!(
        format!("{error}").contains("param.target_missing"),
        "{error}"
    );
}
#[test]
pub(crate) fn the_same_batch_on_two_identical_databases_is_deterministic() {
    let patch = ParamPatch {
        seq: ParamSeq(7),
        before: Some(row(7, "r", Expr::num(10.0))),
        after: Some(row(
            7,
            "r",
            Expr::binary(BinaryOp::Mul, Expr::num(10.0), Expr::num(3.0)),
        )),
    };
    let mut left = bound_db();
    let mut right = bound_db();
    let a = left
        .apply_parametric_update("same", TransactionId(1), std::slice::from_ref(&patch), &[])
        .expect("apply");
    let b = right
        .apply_parametric_update("same", TransactionId(1), &[patch], &[])
        .expect("apply");
    assert_eq!(a, b, "same input, same outcome");
    assert_eq!(radius_of(&left), 30.0);
    assert_eq!(radius_of(&right), 30.0);
}

// ------------------------------------------------- load-time reconciliation ---
pub(crate) fn snapshot_of(db: &DrawingDatabase) -> DocumentSnapshot {
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .expect("snapshot")
}
/// A circle stored with `stored`, bound to a parameter that evaluates to
/// `evaluated`. The builder does not derive geometry, so the two may disagree —
/// that is exactly what an archive written elsewhere looks like.
pub(crate) fn stale_radius_db(stored: f64, evaluated: f64) -> DrawingDatabase {
    let mut parameters = ParamTable::new();
    parameters
        .insert(row(7, "r", Expr::num(evaluated)))
        .expect("row");
    let mut b = base(stored);
    b.set_parameters(parameters).expect("parameters");
    b.set_param_bindings(
        EntityId(1),
        bindings("radius", Expr::reference(ParamSeq(7))),
    )
    .expect("bindings");
    b.finish()
        .expect("the builder validates slots, not geometry")
}
#[test]
pub(crate) fn a_stale_stored_radius_is_diagnosed_but_not_rewritten_on_open() {
    let db = stale_radius_db(10.0, 20.0);
    assert_eq!(radius_of(&db), 10.0, "the builder stored the row as given");
    let revision = db.revision();

    let loaded = DrawingDatabase::from_snapshot(&snapshot_of(&db)).expect("open");
    assert_eq!(
        radius_of(&loaded),
        10.0,
        "load is a diagnosis: the archive stays the authority until an edit"
    );
    assert_eq!(
        loaded.revision(),
        revision,
        "load derivation is not an edit"
    );
    assert_eq!(loaded.param_diagnostics().len(), 1);
    let diagnostic = &loaded.param_diagnostics()[0];
    assert_eq!(diagnostic.entity, Some(EntityId(1)));
    assert_eq!(diagnostic.code, cad_domain::param::PARAM_RECOMPUTED);
    assert!(
        diagnostic.detail.contains("stored geometry disagrees"),
        "{}",
        diagnostic.detail
    );
}
#[test]
pub(crate) fn a_degenerate_binding_keeps_stored_geometry_and_repeats_on_reopen() {
    let db = stale_radius_db(10.0, 0.0);
    let first = DrawingDatabase::from_snapshot(&snapshot_of(&db)).expect("open");
    assert_eq!(radius_of(&first), 10.0, "geometry is never fabricated");
    assert_eq!(first.param_diagnostics().len(), 1);
    assert_eq!(
        first.param_diagnostics()[0].code,
        cad_domain::param::PARAM_BLOCKED
    );
    assert!(
        first.param_diagnostics()[0]
            .detail
            .contains(PARAM_GEOMETRY_FAILED),
        "{}",
        first.param_diagnostics()[0].detail
    );

    // Saving and reopening replays the same pure derivation: the identical
    // diagnostic must come back, not a silent success.
    let second = DrawingDatabase::from_snapshot(&snapshot_of(&first)).expect("reopen");
    assert_eq!(radius_of(&second), 10.0);
    assert_eq!(second.param_diagnostics(), first.param_diagnostics());
}

// ------------------------------------------------ bind / unbind replay ---
pub(crate) fn circle_geometry(radius: f64) -> SemanticGeometry {
    SemanticGeometry::Circle {
        center: Point3::default(),
        normal: Point3::default(),
        radius,
    }
}

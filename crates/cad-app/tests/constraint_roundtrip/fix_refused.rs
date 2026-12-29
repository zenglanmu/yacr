
#[test]
pub(crate) fn fix_is_refused_in_viewer_mode_without_writing() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 5.0]);
    let before = line_of(&source, line_id);
    source
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("viewer");

    let error = fix_error(&mut source, &[line_id]);
    assert!(
        matches!(error, cad_domain::CadError::PermissionDenied),
        "{error:?}"
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(line_of(&source, line_id), before);
}

#[test]
pub(crate) fn fix_rows_reject_missing_and_bad_fixed_values() {
    use cad_domain::constraint::{ConstraintKind, ConstraintRow, ConstraintTable};

    let missing = serde_json::json!({ "kind": "fix", "entities": [7] });
    let error = ConstraintTable::from_json(&[missing]).expect_err("no fixed target");
    assert!(error.starts_with("constraint.fixed:"), "{error}");

    for fixed in [
        vec![1.0],
        vec![1.0, 2.0, 3.0, 4.0, 5.0],
        vec![f64::NAN, 2.0],
    ] {
        let table = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Fix,
            entities: vec![7],
            value: None,
            fixed,
        }]);
        assert!(
            matches!(&table, Err(error) if error.starts_with("constraint.fixed:")),
            "{table:?}"
        );
    }

    let valued = ConstraintTable::from_rows(vec![ConstraintRow {
        kind: ConstraintKind::Fix,
        entities: vec![7],
        value: Some(1.0),
        fixed: vec![1.0, 2.0],
    }]);
    assert!(
        matches!(&valued, Err(error) if error.starts_with("constraint.value:")),
        "{valued:?}"
    );

    let stray = ConstraintTable::from_rows(vec![ConstraintRow {
        kind: ConstraintKind::Horizontal,
        entities: vec![7],
        value: None,
        fixed: vec![1.0, 2.0],
    }]);
    assert!(
        matches!(&stray, Err(error) if error.starts_with("constraint.fixed:")),
        "{stray:?}"
    );
}

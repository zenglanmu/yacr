
#[test]
pub(crate) fn delconstraint_drops_symmetric_radials_and_frees_the_radials() {
    let mut source = controller();
    let first = circle(&mut source, [2.0, 3.0], [4.0, 3.0]);
    let second = circle(&mut source, [12.0, 6.0], [16.0, 6.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    select(&mut source, &[first, second, axis]);
    constrain(&mut source, SketchConstraint::Symmetric);
    let first_before = radial_of(&source, first);
    let second_before = radial_of(&source, second);
    let axis_before = line_of(&source, axis);
    let undo_before = undo_depth(&source);

    select(&mut source, &[second]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(radial_of(&source, first), first_before);
    assert_eq!(radial_of(&source, second), second_before);
    assert_eq!(line_of(&source, axis), axis_before);
    assert_eq!(undo_depth(&source), undo_before);
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted symmetric-radials relation leaves no table behind"
    );
}

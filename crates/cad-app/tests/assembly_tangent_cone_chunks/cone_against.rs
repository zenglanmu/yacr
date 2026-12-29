
#[test]
fn cone_against_cone_tangent_creates_a_mate_in_either_order() {
    for (first_id, second_id) in [(100u128, 103u128), (103, 100)] {
        let mut controller = controller_with(database());
        let first_before = cone_face(&controller, first_id);
        let second_before = cone_face(&controller, second_id);
        let first_placement = body_placement(&controller, first_id);
        let second_placement = body_placement(&controller, second_id);
        let depth_before = undo_depth(&controller);

        select(
            &mut controller,
            &[
                (first_id, Some("brep:face:0/0")),
                (second_id, Some("brep:face:0/0")),
            ],
        );
        let outcome = tangent(&mut controller).expect("the cone/cone tangent mate is created");
        assert!(
            outcome
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "assembly.mate.applied"),
            "{:?}",
            outcome.diagnostics
        );
        assert_eq!(controller.session.assembly_mates.len(), 1);
        let mate = &controller.session.assembly_mates[0];
        assert_eq!(mate.kind, MateKind::Tangent);
        assert_eq!(mate.value, None);
        assert_eq!(
            mate.components,
            vec![EntityId(first_id), EntityId(second_id)]
        );
        assert!(!mate.flipped);
        assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

        assert_same_placement(
            &first_placement,
            &body_placement(&controller, first_id),
            "the first cone stays put",
        );
        assert!(
            body_placement(&controller, second_id) != second_placement,
            "the second cone actually moves"
        );
        let first_after = cone_face(&controller, first_id);
        assert!(length(sub(first_after.0, first_before.0)) < 1e-9);
        assert!(length(sub(first_after.1, first_before.1)) < 1e-9);
        let second_after = cone_face(&controller, second_id);
        assert!(
            length(sub(second_after.0, second_before.0)) > 1e-6,
            "the second cone apex moves onto the common ruling"
        );
        assert!(
            length(sub(second_after.1, second_before.1)) > 1e-6,
            "the second cone axis rotates onto the common plane"
        );
        assert_cone_cone_tangent(&controller, first_id, second_id);

        // Re-solving the settled pair writes nothing and dedupes.
        select(
            &mut controller,
            &[
                (first_id, Some("brep:face:0/0")),
                (second_id, Some("brep:face:0/0")),
            ],
        );
        let again = tangent(&mut controller).expect("repeat cone/cone tangent");
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert!(
            again.objects.is_empty(),
            "a settled cone/cone tangent writes nothing"
        );
        assert_eq!(undo_depth(&controller), depth_before + 1);
        let settled = cone_face(&controller, second_id);
        assert!(length(sub(settled.0, second_after.0)) < 1e-9);
        assert!(length(sub(settled.1, second_after.1)) < 1e-9);

        // Undo restores the moved cone; the session mate row stays.
        execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
        let undone = cone_face(&controller, second_id);
        assert!(
            length(sub(undone.0, second_before.0)) < 1e-9,
            "undo restores the pre-mate apex: {undone:?}"
        );
        assert!(
            length(sub(undone.1, second_before.1)) < 1e-9,
            "undo restores the pre-mate axis: {undone:?}"
        );
        assert_eq!(
            controller.session.assembly_mates.len(),
            1,
            "the session mate row is not part of the undo record"
        );
    }
}

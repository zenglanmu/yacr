
#[test]
fn a_hatch_on_a_locked_or_frozen_layer_skips_the_rebuild_and_keeps_its_association() {
    for (locked, frozen) in [(true, false), (false, true)] {
        let (_, geometry) = square(1, 0.0, 10.0, 0.0);
        let (mut app, mut session) =
            app_with_two_layers(vec![entity_on(1, geometry, LayerId(0), 0)]);
        session.active_layer = LayerId(1);
        let hatch_id = run(&mut app, &mut session, &[1])
            .expect("HATCH on layer 1")
            .objects[0]
            .0;
        assert_eq!(
            stored_entity(&app, hatch_id).layer,
            LayerId(1),
            "the hatch lives on its own layer"
        );
        let before = stored_hatch(&app, hatch_id);
        set_layer_flags(&mut app, LayerId(1), false, frozen, locked);
        let undo_before = undo_depth(&app);

        let outcome = move_entities(&mut app, &mut session, &[1], p3(2.0, 0.0, 0.0));

        assert_eq!(
            stored_hatch(&app, hatch_id),
            before,
            "locked/frozen hatch layer skips the update and keeps the association"
        );
        assert_eq!(undo_depth(&app), undo_before + 1, "MOVE is one undo step");
        assert!(!has_diagnostic(&outcome, "hatch.rebuilt"));
        assert!(!has_diagnostic(&outcome, "hatch.association_lost"));
        match stored_entity(&app, 1).geometry {
            SemanticGeometry::Polyline { points, .. } => {
                assert_eq!(points[0], p3(2.0, 0.0, 0.0), "the boundary still moved");
            }
            other => panic!("expected the moved square, got {other:?}"),
        }
    }
}

#[test]
fn an_off_or_frozen_boundary_layer_keeps_the_association_and_rebuilds() {
    for (off, frozen) in [(true, false), (false, true)] {
        let (_, geometry) = square(1, 0.0, 10.0, 0.0);
        let (mut app, mut session) =
            app_with_two_layers(vec![entity_on(1, geometry, LayerId(1), 0)]);
        let hatch_id = run(&mut app, &mut session, &[1])
            .expect("HATCH on layer 0")
            .objects[0]
            .0;
        assert_eq!(stored_entity(&app, hatch_id).layer, LayerId(0));
        let before = stored_hatch(&app, hatch_id);
        set_layer_flags(&mut app, LayerId(1), off, frozen, false);
        let undo_before = undo_depth(&app);

        let outcome = move_entities(&mut app, &mut session, &[1], p3(3.0, 0.0, 0.0));

        let after = stored_hatch(&app, hatch_id);
        assert_eq!(
            after.assoc(),
            before.assoc(),
            "an off/frozen boundary layer keeps the association"
        );
        assert_eq!(after.loops()[0].points[0], [3.0, 0.0]);
        assert_eq!(undo_depth(&app), undo_before + 1, "MOVE is one undo step");
        assert!(has_diagnostic(&outcome, "hatch.rebuilt"));
    }
}


#[test]
fn tangent_refuses_a_cone_sphere_pair_with_the_tangency_point_below_the_apex() {
    let apex_z = cone_apex_z();
    // Centre on the axis 3 behind the apex, radius 2: f = +1.5 picks the
    // outside family and u_T = -3.25 + 1 = -2.25 < 0.
    for refs in [
        [(100, Some(FACE)), (101, Some(FACE))],
        [(101, Some(FACE)), (100, Some(FACE))],
    ] {
        let mut controller = controller_with(database([0.0, 0.0, apex_z - 3.0], 2.0));
        let bodies = [100u128, 101, 102];
        let placements = |controller: &HostController| -> Vec<BodyPlacement> {
            bodies
                .iter()
                .map(|id| body_placement(controller, *id))
                .collect()
        };
        let before = placements(&controller);
        let depth_before = undo_depth(&controller);
        select(&mut controller, &refs);
        let error = tangent(&mut controller).expect_err("tangency point below the apex");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
            "{refs:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty());
        assert_eq!(undo_depth(&controller), depth_before);
        let after = placements(&controller);
        for (index, id) in bodies.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &after[index],
                &format!("body {id} stays put for {refs:?}"),
            );
        }
    }
}

#[test]
fn tangent_still_refuses_cone_edge_pairs() {
    let mut controller = controller_with(database([10.0, 0.0, 2.0], 2.0));
    let bodies = [100u128, 101, 102];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    let edge = "mesh:edge-vertices:0:1";
    #[allow(clippy::type_complexity)]
    let cases: [([(u128, Option<&str>); 2], &str); 2] = [
        ([(101, Some(FACE)), (101, Some(edge))], "cone-edge"),
        ([(101, Some(edge)), (101, Some(FACE))], "edge-cone"),
    ];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = tangent(&mut controller).expect_err(label);
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
            "{label}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{label}");
        assert_eq!(
            undo_depth(&controller),
            depth_before,
            "{label}: a refused tangent writes no undo record"
        );
        let after = placements(&controller);
        for (index, id) in bodies.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &after[index],
                &format!("{label}: body {id} stays put"),
            );
        }
    }
}

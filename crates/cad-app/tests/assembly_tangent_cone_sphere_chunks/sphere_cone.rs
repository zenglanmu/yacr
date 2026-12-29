
#[test]
fn sphere_then_cone_moves_the_cone_onto_the_outside_family() {
    let mut controller = controller_with(database([10.0, 0.0, 2.0], 2.0));
    let sphere_before = body_placement(&controller, 100);
    let cone_before = body_placement(&controller, 101);
    let (center_before, radius_before) = sphere_face(&controller, 100);
    let (apex_before, axis_before, sin_half, cos_half) = cone_face(&controller, 101);
    assert!((radius_before - 2.0).abs() < 1e-9);
    assert!((sin_half - 0.5).abs() < 1e-9);
    assert!((cos_half - 3.0f64.sqrt() / 2.0).abs() < 1e-9);
    assert!((axis_before.z - 1.0).abs() < 1e-9);
    assert!(
        (apex_before.z - cone_apex_z()).abs() < 1e-9,
        "the fixture apex is (0, 0, 6 - 4 sqrt(3)): {apex_before:?}"
    );
    let initial = cone_sphere_geometry(center_before, apex_before, axis_before, sin_half, cos_half);
    let expected_f = 3.0 * 3.0f64.sqrt() + 2.0;
    assert!((initial.f - expected_f).abs() < 1e-9, "{}", initial.f);
    assert!(initial.f > radius_before);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    let outcome = tangent(&mut controller).expect("tangent mate");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let mate = &controller.session.assembly_mates[0];
    assert_eq!(mate.kind, MateKind::Tangent);
    assert_eq!(mate.value, None);
    assert!(!mate.flipped);
    assert_eq!(
        mate.sub_elements,
        vec![Some(FACE.to_string()), Some(FACE.to_string())]
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    // The sphere (the first reference) stays put; the cone only translates.
    assert_same_placement(
        &sphere_before,
        &body_placement(&controller, 100),
        "the first (sphere) component stays put",
    );
    let cone_after = body_placement(&controller, 101);
    assert_same_matrix(&cone_before.0, &cone_after.0, "the cone has no rotation");
    assert!((cone_before.2 - cone_after.2).abs() < 1e-9);
    let (apex_after, axis_after, sin_after, cos_after) = cone_face(&controller, 101);
    assert!(
        length(sub(axis_after, axis_before)) < 1e-9,
        "the cone axis is unchanged: {axis_after:?}"
    );
    // t = 2 - (3 sqrt(3) + 2) = -3 sqrt(3); g = (sqrt(3)/2, 0, -1/2), the cone
    // moves by -t g = (9/2, 0, -3 sqrt(3)/2).
    let expected_translation = p(4.5, 0.0, -1.5 * 3.0f64.sqrt());
    assert!(
        length(sub(cone_after.1, expected_translation)) < 1e-9,
        "the cone translates by (9/2, 0, -3 sqrt(3)/2): {:?}",
        cone_after.1
    );
    assert!(
        length(sub(apex_after, add(apex_before, expected_translation))) < 1e-9,
        "the apex follows the same translation: {apex_after:?}"
    );
    let final_geometry =
        cone_sphere_geometry(center_before, apex_after, axis_after, sin_after, cos_after);
    assert!(
        (final_geometry.f - radius_before).abs() < 1e-9,
        "f' = +r_s on the outside family: {}",
        final_geometry.f
    );
    let (u_t, formula) = tangency_point_u(&controller, 100, 101, 1.0);
    assert!((u_t - formula).abs() < 1e-9, "{u_t} vs {formula}");
    assert!((u_t - (final_geometry.u + radius_before * sin_after)).abs() < 1e-9);
    assert!(
        u_t >= 0.0,
        "the tangency point is on the positive nappe: {u_t}"
    );
    // Re-solving the settled pair writes nothing and does not duplicate the mate.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled cone/sphere tangent writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1);
    // Undo restores the pre-mate cone placement; the session mate row stays.
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_same_placement(
        &cone_before,
        &body_placement(&controller, 101),
        "undo restores the pre-mate cone placement",
    );
    assert_same_placement(
        &sphere_before,
        &body_placement(&controller, 100),
        "the sphere arrives untouched",
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
}

#[test]
fn cone_then_sphere_moves_the_sphere_by_the_gradient_shift() {
    let mut controller = controller_with(database([10.0, 0.0, 2.0], 2.0));
    let sphere_before = body_placement(&controller, 100);
    let cone_before = body_placement(&controller, 101);
    let (center_before, radius_before) = sphere_face(&controller, 100);
    let (apex_before, axis_before, sin_half, cos_half) = cone_face(&controller, 101);
    let initial = cone_sphere_geometry(center_before, apex_before, axis_before, sin_half, cos_half);
    let t = radius_before - initial.f;
    let expected_shift = scale(initial.g, t);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(101, Some(FACE)), (100, Some(FACE))]);
    let outcome = tangent(&mut controller).expect("tangent mate");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    // The cone (the first reference) stays put; the sphere only translates.
    assert_same_placement(
        &cone_before,
        &body_placement(&controller, 101),
        "the first (cone) component stays put",
    );
    let sphere_after = body_placement(&controller, 100);
    assert_same_matrix(
        &sphere_before.0,
        &sphere_after.0,
        "the sphere has no rotation",
    );
    assert!(
        length(sub(sphere_after.1, expected_shift)) < 1e-9,
        "the sphere translates by t*g = {:?}: {:?}",
        expected_shift,
        sphere_after.1
    );
    let (center_after, radius_after) = sphere_face(&controller, 100);
    assert!((radius_after - radius_before).abs() < 1e-9);
    assert!(
        length(sub(center_after, add(center_before, expected_shift))) < 1e-9,
        "the centre follows t*g: {center_after:?}"
    );
    let final_geometry =
        cone_sphere_geometry(center_after, apex_before, axis_before, sin_half, cos_half);
    assert!(
        (final_geometry.f - radius_before).abs() < 1e-9,
        "f' = +r_s: {}",
        final_geometry.f
    );
    let (u_t, formula) = tangency_point_u(&controller, 100, 101, 1.0);
    assert!((u_t - formula).abs() < 1e-9);
    assert!(u_t >= 0.0, "{u_t}");
    // Re-solving the settled pair writes nothing.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "settled cone/sphere writes nothing"
    );
    // Undo restores the sphere placement.
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_same_placement(
        &sphere_before,
        &body_placement(&controller, 100),
        "undo restores the pre-mate sphere placement",
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
}

#[test]
fn an_inside_sphere_on_the_axis_is_solved_in_one_step_in_either_order() {
    for cone_moves in [false, true] {
        let apex_z = cone_apex_z();
        let mut controller = controller_with(database([0.0, 0.0, apex_z + 3.0], 2.0));
        let sphere_before = body_placement(&controller, 100);
        let cone_before = body_placement(&controller, 101);
        let (center_before, _radius_before) = sphere_face(&controller, 100);
        let (apex_before, axis_before, sin_half, cos_half) = cone_face(&controller, 101);
        let initial =
            cone_sphere_geometry(center_before, apex_before, axis_before, sin_half, cos_half);
        assert!(
            initial.rho < 1e-9,
            "the inside fixture centre starts on the axis: {}",
            initial.rho
        );
        // rho = 0, f = -u sin = -1.5 < 0 -> the inside family (-1).
        assert!((initial.f + 1.5).abs() < 1e-9, "{}", initial.f);
        let depth_before = undo_depth(&controller);
        let refs: [(u128, Option<&str>); 2] = if cone_moves {
            [(100, Some(FACE)), (101, Some(FACE))]
        } else {
            [(101, Some(FACE)), (100, Some(FACE))]
        };
        select(&mut controller, &refs);
        let outcome = tangent(&mut controller).expect("tangent mate");
        assert!(outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
        if cone_moves {
            assert_same_placement(
                &sphere_before,
                &body_placement(&controller, 100),
                "the sphere stays put when the cone moves",
            );
            let cone_after = body_placement(&controller, 101);
            assert_same_matrix(&cone_before.0, &cone_after.0, "the cone has no rotation");
            assert!(
                length(sub(cone_after.1, p(0.0, 0.0, -1.0))) < 1e-9,
                "the cone moves down one unit along the axis: {:?}",
                cone_after.1
            );
            let (apex_after, _, _, _) = cone_face(&controller, 101);
            assert!(
                (apex_after.x.abs() < 1e-9)
                    && (apex_after.y.abs() < 1e-9)
                    && (apex_after.z - (apex_z - 1.0)).abs() < 1e-9,
                "{apex_after:?}"
            );
        } else {
            assert_same_placement(
                &cone_before,
                &body_placement(&controller, 101),
                "the cone stays put when the sphere moves",
            );
            let sphere_after = body_placement(&controller, 100);
            assert_same_matrix(
                &sphere_before.0,
                &sphere_after.0,
                "the sphere has no rotation",
            );
            assert!(
                length(sub(sphere_after.1, p(0.0, 0.0, 1.0))) < 1e-9,
                "the sphere moves straight up the axis: {:?}",
                sphere_after.1
            );
            let (center_after, _) = sphere_face(&controller, 100);
            assert!(
                (center_after.x.abs() < 1e-9)
                    && (center_after.y.abs() < 1e-9)
                    && (center_after.z - (apex_z + 4.0)).abs() < 1e-9,
                "{center_after:?}"
            );
        }
        // Final relative geometry: rho = 0, u = r_s / sin = 4, f' = -r_s.
        let (center_after, radius_after) = sphere_face(&controller, 100);
        let (apex_after, axis_after, sin_after, cos_after) = cone_face(&controller, 101);
        let final_geometry =
            cone_sphere_geometry(center_after, apex_after, axis_after, sin_after, cos_after);
        assert!(final_geometry.rho < 1e-9, "{}", final_geometry.rho);
        assert!(
            (final_geometry.u - 4.0).abs() < 1e-9,
            "{}",
            final_geometry.u
        );
        assert!(
            (final_geometry.f + radius_after).abs() < 1e-9,
            "f' = -r_s: {}",
            final_geometry.f
        );
        let (u_t, formula) = tangency_point_u(&controller, 100, 101, -1.0);
        assert!((u_t - formula).abs() < 1e-9, "{u_t} vs {formula}");
        assert!((u_t - 3.0).abs() < 1e-9, "u_T = 4 - 2*0.5 = 3: {u_t}");
        assert!(u_t >= 0.0, "{u_t}");
        // The inside solve is one-shot: repeating MATE is a no-op.
        let again = tangent(&mut controller).expect("repeat tangent");
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert!(
            again.objects.is_empty(),
            "settled inside cone/sphere writes nothing"
        );
        let depth_after = undo_depth(&controller);
        assert_eq!(depth_after, depth_before + 1);
    }
}

#[test]
fn mateflip_switches_cone_sphere_between_outside_and_inside_and_back() {
    for sphere_first in [false, true] {
        let mut controller = controller_with(database([10.0, 0.0, 2.0], 2.0));
        let refs: [(u128, Option<&str>); 2] = if sphere_first {
            [(100, Some(FACE)), (101, Some(FACE))]
        } else {
            [(101, Some(FACE)), (100, Some(FACE))]
        };
        select(&mut controller, &refs);
        tangent(&mut controller).expect("tangent mate");
        let depth_after_tangent = undo_depth(&controller);
        let (saved_center, saved_radius) = sphere_face(&controller, 100);
        let (saved_apex, saved_axis, sin_half, cos_half) = cone_face(&controller, 101);
        let outside =
            cone_sphere_geometry(saved_center, saved_apex, saved_axis, sin_half, cos_half);
        assert!(
            (outside.f - saved_radius).abs() < 1e-9,
            "outside family first: {}",
            outside.f
        );
        let outcome = mateflip(&mut controller).expect("MATEFLIP");
        assert!(
            outcome.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == "mateflip.applied"
                    && diagnostic.message.contains("tangent")
                    && diagnostic.message.contains("flipped=true")
            }),
            "{:?}",
            outcome.diagnostics
        );
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert!(controller.session.assembly_mates[0].flipped);
        assert_eq!(
            undo_depth(&controller),
            depth_after_tangent + 1,
            "one undo step per flip"
        );
        let (inside_center, inside_radius) = sphere_face(&controller, 100);
        let (inside_apex, inside_axis, inside_sin, inside_cos) = cone_face(&controller, 101);
        let inside = cone_sphere_geometry(
            inside_center,
            inside_apex,
            inside_axis,
            inside_sin,
            inside_cos,
        );
        assert!(
            (inside.f + inside_radius).abs() < 1e-9,
            "the flip moves to the inside family f = -r_s: {}",
            inside.f
        );
        assert!(
            length(sub(
                sub(inside_center, inside_apex),
                sub(saved_center, saved_apex)
            )) > 1e-3,
            "the flip changes the relative centre/apex placement"
        );
        let (u_t, formula) = tangency_point_u(&controller, 100, 101, -1.0);
        assert!((u_t - formula).abs() < 1e-9, "{u_t} vs {formula}");
        assert!(
            u_t >= 0.0,
            "inside tangency point on the positive nappe: {u_t}"
        );
        let back = mateflip(&mut controller).expect("MATEFLIP back");
        assert!(
            back.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == "mateflip.applied"
                    && diagnostic.message.contains("tangent")
                    && diagnostic.message.contains("flipped=false")
            }),
            "{:?}",
            back.diagnostics
        );
        assert!(!controller.session.assembly_mates[0].flipped);
        let (back_center, back_radius) = sphere_face(&controller, 100);
        let (back_apex, back_axis, back_sin, back_cos) = cone_face(&controller, 101);
        let back_geometry =
            cone_sphere_geometry(back_center, back_apex, back_axis, back_sin, back_cos);
        assert!(
            (back_geometry.f - back_radius).abs() < 1e-9,
            "the second flip returns to the outside family: {}",
            back_geometry.f
        );
        assert!(
            length(sub(back_center, saved_center)) < 1e-9
                && length(sub(back_apex, saved_apex)) < 1e-9,
            "the second flip restores the outside placement: {back_center:?} {back_apex:?}"
        );
        // A further flip moves to the inside family again; undo restores the
        // pre-flip geometry while the session mate keeps its toggled flag.
        mateflip(&mut controller).expect("third MATEFLIP");
        assert!(controller.session.assembly_mates[0].flipped);
        let (third_center, third_radius) = sphere_face(&controller, 100);
        let (third_apex, third_axis, _, _) = cone_face(&controller, 101);
        let third = cone_sphere_geometry(third_center, third_apex, third_axis, back_sin, back_cos);
        assert!((third.f + third_radius).abs() < 1e-9, "{}", third.f);
        execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
        let (undone_center, undone_radius) = sphere_face(&controller, 100);
        let (undone_apex, undone_axis, _, _) = cone_face(&controller, 101);
        let undone =
            cone_sphere_geometry(undone_center, undone_apex, undone_axis, back_sin, back_cos);
        assert!(
            (undone.f - undone_radius).abs() < 1e-9,
            "undo restores the pre-flip outside family: {}",
            undone.f
        );
        assert!(
            length(sub(undone_center, saved_center)) < 1e-9
                && length(sub(undone_apex, saved_apex)) < 1e-9,
            "undo restores the pre-flip placement"
        );
        assert!(
            controller.session.assembly_mates[0].flipped,
            "the session mate metadata is not part of the undo record"
        );
    }
}

#[test]
fn a_cone_sphere_tangent_survives_reopen_on_the_saved_family() {
    for flipped in [false, true] {
        let mut controller = controller_with(database([10.0, 0.0, 2.0], 2.0));
        select(&mut controller, &[(101, Some(FACE)), (100, Some(FACE))]);
        tangent(&mut controller).expect("tangent mate");
        if flipped {
            mateflip(&mut controller).expect("MATEFLIP");
        }
        let (saved_center, saved_radius) = sphere_face(&controller, 100);
        let (saved_apex, saved_axis, sin_half, cos_half) = cone_face(&controller, 101);
        let expected = if flipped { -saved_radius } else { saved_radius };
        let saved_geometry =
            cone_sphere_geometry(saved_center, saved_apex, saved_axis, sin_half, cos_half);
        assert!(
            (saved_geometry.f - expected).abs() < 1e-9,
            "saved family f = {expected}: {}",
            saved_geometry.f
        );
        let snapshot = controller.snapshot_document().expect("snapshot");
        let rows = snapshot
            .tables
            .get(cad_db::TableKind::Mates)
            .expect("mates table");
        assert_eq!(rows[0]["kind"], "tangent");
        // An unflipped row omits `flipped` (the table writes it only when true).
        let saved_flipped = rows[0]
            .get("flipped")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false);
        assert_eq!(saved_flipped, flipped);
        assert_eq!(
            rows[0]["sub_elements"],
            serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
        );
        let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
        reopened
            .install_snapshot(
                &snapshot,
                PersistenceState::untitled(),
                Some("tangent cone sphere".into()),
            )
            .expect("install");
        assert_eq!(reopened.session.assembly_mates.len(), 1);
        assert_eq!(reopened.session.assembly_mates[0].flipped, flipped);
        let (reopen_center, reopen_radius) = sphere_face(&reopened, 100);
        let (reopen_apex, reopen_axis, reopen_sin, reopen_cos) = cone_face(&reopened, 101);
        let reopen_geometry = cone_sphere_geometry(
            reopen_center,
            reopen_apex,
            reopen_axis,
            reopen_sin,
            reopen_cos,
        );
        assert!(
            (reopen_geometry.f - expected).abs() < 1e-9,
            "reopen keeps the saved family f = {expected}: {}",
            reopen_geometry.f
        );
        assert!(length(sub(reopen_center, saved_center)) < 1e-9);
        assert!(length(sub(reopen_apex, saved_apex)) < 1e-9);
        assert!(length(sub(reopen_axis, saved_axis)) < 1e-9);
        assert!((reopen_radius - saved_radius).abs() < 1e-9);
        select(&mut reopened, &[(101, Some(FACE)), (100, Some(FACE))]);
        let again = tangent(&mut reopened).expect("settled reopened tangent");
        assert!(
            again.objects.is_empty(),
            "the reopened cone/sphere tangent is already settled"
        );
        assert_eq!(reopened.session.assembly_mates.len(), 1);
    }
}

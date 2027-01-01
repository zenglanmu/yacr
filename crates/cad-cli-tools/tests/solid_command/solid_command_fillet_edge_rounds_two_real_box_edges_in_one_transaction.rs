#![allow(unused_imports, unused_macros)]
use super::*;

/// Round 61 real-kernel contract: `FILLETEDGE` with **two** edge seeds.
///
/// The unit cube is rounded (r = 0.1) on two opposite full-length `x` edges:
/// the bottom-back edge (`y = 1`, `z = 0`, the kernel's own one-round contract
/// seed) and the top-front edge (`y = 0`, `z = 1`). The second seed stays
/// nearest its own intact edge after the first round. Both rounds are
/// simulated on the evolving body and committed as one in-place transaction:
/// one revision, one undo entry, two cylinder faces, and the volume drops by
/// two `(1 − π/4)·r²` round prisms.
///
/// **Evidence boundary**: Linux x86-64 real-`solidcore` contract (no GPU, no
/// window, no carrier); not visual/pixel/performance evidence.
#[test]
pub(crate) fn fillet_edge_rounds_two_real_box_edges_in_one_transaction() {
    let mut controller = modeler_controller();
    let document = controller.document_id;
    run_body(
        &mut controller,
        ExtendedCommandId::Box,
        vec![p(0.0, 0.0, 0.0), p(1.0, 1.0, 1.0)],
    );
    let ids = solid_ids(&controller);
    assert_eq!(ids.len(), 1, "one unit box");
    let body = ids[0];
    select_bodies(&mut controller, &ids);
    set_fillet_radius(&mut controller, 0.1);

    let before_revision = revision_of(&controller);
    let before_brep = stored_brep(&controller, body);
    assert_eq!(
        face_count(&before_brep),
        6,
        "a unit box starts with six faces"
    );
    let before_undo = controller.application.history[&document].undo_depth();

    let first = p(0.5, 1.0, 0.0);
    let second = p(0.5, 0.0, 1.0);
    let outcome = fillet_edge_seeds(&mut controller, body, vec![first, second])
        .expect("the real kernel rounds both planar box edges");
    assert_eq!(outcome.objects, vec![cad_domain::ObjectId(body.0)]);
    assert_eq!(
        revision_of(&controller),
        cad_domain::Revision(before_revision.0 + 1),
        "exactly one revision bump for the whole run"
    );
    assert_eq!(
        controller.application.history[&document].undo_depth(),
        before_undo + 1,
        "exactly one undo entry for the whole run"
    );
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "filletedge.applied")
            .count(),
        2,
        "one applied diagnostic per edge, in pick order"
    );

    let after_brep = stored_brep(&controller, body);
    assert_eq!(
        face_count(&after_brep),
        8,
        "six box faces plus one round face per edge"
    );
    let cylinders: Vec<&cad_domain::BrepFace> = after_brep
        .shells
        .iter()
        .flat_map(|shell| &shell.faces)
        .filter(|face| matches!(face.surface, cad_domain::BrepSurface::Cylinder { .. }))
        .collect();
    assert_eq!(cylinders.len(), 2, "each round is exactly one cylinder");
    for cylinder in cylinders {
        let cad_domain::BrepSurface::Cylinder { radius, .. } = cylinder.surface else {
            unreachable!("filtered to a cylinder")
        };
        assert!(
            (radius - 0.1).abs() < 1e-9,
            "the radius survives on every edge: {radius}"
        );
    }
    assert_ne!(after_brep, before_brep);

    let measured = massprop_volume(&mut controller);
    let expected = 1.0 - 2.0 * (1.0 - std::f64::consts::FRAC_PI_4) * 0.1 * 0.1;
    let relative = (measured - expected).abs() / expected;
    assert!(
        relative <= 1e-5,
        "measured volume {measured:.15} against the closed form {expected:.15} \
         (relative {relative:.3e})"
    );

    controller
        .application
        .execute(
            &mut controller.session,
            command(
                document,
                controller.viewport_id,
                CommandId::Undo,
                CommandPayload::None,
            ),
        )
        .expect("undo");
    assert_eq!(
        stored_brep(&controller, body),
        before_brep,
        "one undo restores the exact original B-rep"
    );
}

/// Round 61 real-kernel atomicity: a second seed at the centre of the top face
/// names no edge (`solid.edge_not_found`), so the whole command writes nothing —
/// the first edge's simulated round is discarded.
#[test]
pub(crate) fn a_failing_second_round_writes_nothing_through_the_real_kernel() {
    let mut controller = modeler_controller();
    let document = controller.document_id;
    run_body(
        &mut controller,
        ExtendedCommandId::Box,
        vec![p(0.0, 0.0, 0.0), p(1.0, 1.0, 1.0)],
    );
    let ids = solid_ids(&controller);
    let body = ids[0];
    select_bodies(&mut controller, &ids);
    set_fillet_radius(&mut controller, 0.1);
    let before_revision = revision_of(&controller);
    let before_brep = stored_brep(&controller, body);
    let before_undo = controller.application.history[&document].undo_depth();

    let error = fillet_edge_seeds(
        &mut controller,
        body,
        vec![p(0.5, 1.0, 0.0), p(0.5, 0.5, 1.0)],
    )
    .expect_err("the centre of the top face has no edge near it");
    let cad_domain::CadError::Unsupported(text) = error else {
        panic!("a kernel edge refusal is Unsupported, got {error:?}");
    };
    assert!(text.starts_with("solid.edge_not_found:"), "{text}");
    assert_eq!(
        revision_of(&controller),
        before_revision,
        "no revision bump"
    );
    assert_eq!(
        controller.application.history[&document].undo_depth(),
        before_undo,
        "no undo entry"
    );
    assert_eq!(
        stored_brep(&controller, body),
        before_brep,
        "the first round is not partially applied"
    );
}

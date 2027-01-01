#![allow(unused_imports, unused_macros)]
use super::*;

/// Round 61 real-kernel contract: `CHAMFEREDGE` with **two** edge seeds.
///
/// The 2×3×4 box is cut on two opposite full-length `x` edges: the top-front
/// edge (`y = 0`, `z = 4`) and the bottom-back edge (`y = 3`, `z = 0`). The
/// seeds are far apart, so after the first cut the second seed still resolves
/// its own (intact) edge. Both cuts are simulated on the evolving body and
/// committed as one in-place transaction: one revision, one undo entry, one
/// chamfer face per edge, and the volume drops by two `d²/2 · length` prisms.
///
/// **Evidence boundary**: Linux x86-64 real-`solidcore` contract (no GPU, no
/// window, no carrier); not visual/pixel/performance evidence.
#[test]
pub(crate) fn chamfer_edge_cuts_two_real_box_edges_in_one_transaction() {
    let mut controller = modeler_controller();
    let document = controller.document_id;
    run_body(
        &mut controller,
        ExtendedCommandId::Box,
        vec![p(0.0, 0.0, 0.0), p(2.0, 3.0, 4.0)],
    );
    let ids = solid_ids(&controller);
    assert_eq!(ids.len(), 1);
    let body = ids[0];
    select_bodies(&mut controller, &ids);
    set_chamfer_distances(&mut controller, 0.5, 0.5);

    let before_revision = revision_of(&controller);
    let before_brep = stored_brep(&controller, body);
    let before_faces = face_count(&before_brep);
    let before_undo = controller.application.history[&document].undo_depth();

    let first = p(1.0, 0.0, 4.0);
    let second = p(1.0, 3.0, 0.0);
    let outcome = chamfer_edge_seeds(&mut controller, body, vec![first, second])
        .expect("the real kernel chamfers both planar box edges");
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
            .filter(|diagnostic| diagnostic.code == "chamferedge.applied")
            .count(),
        2,
        "one applied diagnostic per edge, in pick order"
    );

    let after_brep = stored_brep(&controller, body);
    assert_eq!(
        face_count(&after_brep),
        before_faces + 2,
        "one chamfer face per cut edge"
    );
    assert_ne!(after_brep, before_brep);

    let measured = massprop_volume(&mut controller);
    let expected = 2.0 * 3.0 * 4.0 - 2.0 * (0.5 * 0.5 * 0.5) * 2.0;
    let relative = (measured - expected).abs() / expected;
    assert!(
        relative <= 1e-5,
        "measured volume {measured:.15} against the closed form {expected:.15} \
         (relative {relative:.3e}); each 0.5 chamfer removes a {:.3} prism",
        0.5 * 0.5 * 0.5 * 2.0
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

/// Round 61 real-kernel atomicity: when the **second** seed names no edge
/// (the centre of the top face, far from every edge), the whole command refuses
/// by the kernel's own `solid.edge_not_found` and writes nothing — the first
/// edge's simulated cut is never committed.
#[test]
pub(crate) fn a_failing_second_edge_writes_nothing_through_the_real_kernel() {
    let mut controller = modeler_controller();
    let document = controller.document_id;
    run_body(
        &mut controller,
        ExtendedCommandId::Box,
        vec![p(0.0, 0.0, 0.0), p(2.0, 3.0, 4.0)],
    );
    let ids = solid_ids(&controller);
    let body = ids[0];
    select_bodies(&mut controller, &ids);
    set_chamfer_distances(&mut controller, 0.5, 0.5);
    let before_revision = revision_of(&controller);
    let before_brep = stored_brep(&controller, body);
    let before_undo = controller.application.history[&document].undo_depth();

    let error = chamfer_edge_seeds(
        &mut controller,
        body,
        vec![p(1.0, 0.0, 4.0), p(1.0, 1.5, 4.0)],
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
        "the first edge is not partially applied"
    );
}

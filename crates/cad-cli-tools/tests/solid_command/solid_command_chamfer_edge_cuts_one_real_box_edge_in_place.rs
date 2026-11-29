#![allow(unused_imports, unused_macros)]
use super::*;

/// **Evidence boundary**: Linux x86-64 contract only (real `solidcore`, no GPU,
/// no window, no carrier); it is not visual/pixel/performance evidence.
#[test]
pub(crate) fn chamfer_edge_cuts_one_real_box_edge_in_place() {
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

    // The middle of the top-front edge (`y = 0`, `z = 4`).
    let seed = p(1.0, 0.0, 4.0);
    let outcome = chamfer_edge(&mut controller, body, seed)
        .expect("the real kernel chamfers a planar box edge");
    assert_eq!(outcome.objects, vec![cad_domain::ObjectId(body.0)]);
    assert_eq!(
        revision_of(&controller),
        cad_domain::Revision(before_revision.0 + 1),
        "exactly one revision bump"
    );
    assert_eq!(
        controller.application.history[&document].undo_depth(),
        before_undo + 1,
        "exactly one undo entry"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "chamferedge.applied"),
        "the success is reported"
    );

    let after_brep = stored_brep(&controller, body);
    assert_eq!(
        face_count(&after_brep),
        before_faces + 1,
        "one chamfer face replaces the edge"
    );
    assert_ne!(after_brep, before_brep);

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
/// **Evidence boundary**: as above — real-kernel contract, not visual evidence.
#[test]
pub(crate) fn a_real_face_centre_seed_is_solid_edge_not_found_and_writes_nothing() {
    let mut controller = modeler_controller();
    run_body(
        &mut controller,
        ExtendedCommandId::Box,
        vec![p(0.0, 0.0, 0.0), p(2.0, 3.0, 4.0)],
    );
    let ids = solid_ids(&controller);
    select_bodies(&mut controller, &ids);
    set_chamfer_distances(&mut controller, 0.5, 0.5);
    let before_revision = revision_of(&controller);
    let before_undo = controller.application.history[&controller.document_id].undo_depth();

    // The centre of the top face: far from every edge.
    let error = chamfer_edge(&mut controller, ids[0], p(1.0, 1.5, 4.0))
        .expect_err("no edge is near the face centre");
    let cad_domain::CadError::Unsupported(text) = error else {
        panic!("a kernel edge refusal is Unsupported, got {error:?}");
    };
    assert!(text.starts_with("solid.edge_not_found:"), "{text}");
    assert_eq!(
        revision_of(&controller),
        before_revision,
        "a refusal writes nothing"
    );
    assert_eq!(
        controller.application.history[&controller.document_id].undo_depth(),
        before_undo,
        "a refusal records no undo"
    );
    assert_eq!(solid_count(&controller), 1, "the body is unchanged");
}
/// Inverted from `a_real_curved_cylinder_chamfer_is_solid_lift_requires_planar`.
///
/// A curved body now lifts, so the chamfer reaches the **pick** — and stops there:
/// the cylinder's only `Line` edge is the seam the writer reconstructs to close the
/// record, and a seam (both its uses on one face) is not an edge a user can select.
/// The refusal is therefore `solid.edge_not_found`, naming the seam it will not
/// hand over, and the body is unchanged. Cutting a cylinder's rim needs a
/// curve-edge selector, which is P2.2.
///
/// **Evidence boundary**: real-kernel contract on Linux x86-64. The refusal is
/// the modeler's own answer; no GPU/window/carrier is involved.
#[test]
pub(crate) fn a_real_curved_cylinder_chamfer_finds_no_pickable_edge() {
    let mut controller = modeler_controller();
    run_body(
        &mut controller,
        ExtendedCommandId::Cylinder,
        vec![p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), p(0.0, 0.0, 5.0)],
    );
    let ids = solid_ids(&controller);
    select_bodies(&mut controller, &ids);
    set_chamfer_distances(&mut controller, 0.5, 0.5);
    let before_revision = revision_of(&controller);
    let before_undo = controller.application.history[&controller.document_id].undo_depth();

    // A point on the cylinder's top rim: the edge a cylinder actually has.
    let error = chamfer_edge(&mut controller, ids[0], p(2.0, 0.0, 5.0))
        .expect_err("a cylinder's rim has no pickable straight edge");
    let cad_domain::CadError::Unsupported(text) = error else {
        panic!("a capability refusal is Unsupported, got {error:?}");
    };
    assert!(
        !text.starts_with("solid.lift_requires_planar:"),
        "a curved operand no longer refuses at the lift: {text}"
    );
    assert!(
        text.starts_with("solid.edge_not_found:"),
        "the only Line edge is a seam, which is not pickable: {text}"
    );
    assert!(
        text.contains("seam"),
        "the refusal says the seam is what it skipped: {text}"
    );
    assert_eq!(revision_of(&controller), before_revision);
    assert_eq!(
        controller.application.history[&controller.document_id].undo_depth(),
        before_undo
    );
    assert_eq!(solid_count(&controller), 1, "the cylinder is unchanged");
}

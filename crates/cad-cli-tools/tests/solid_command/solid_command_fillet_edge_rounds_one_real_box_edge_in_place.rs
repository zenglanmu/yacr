#![allow(unused_imports, unused_macros)]
use super::*;

/// `FILLETEDGE` through the **real** `solidcore` modeler: one constant-radius
/// round on one straight edge of a unit box, committed in place.
///
/// The command reads the seed point and `ToolParameter::FilletRadius`, sends
/// `SolidOperation::Fillet` to the injected modeler and replaces the selected
/// `AcDb3dSolid` row without changing its id or type key. `MASSPROP` then
/// measures the stored exact body against the closed form
/// `V = 1 − (1 − π/4)·r²`.
///
/// **Evidence boundary**: Linux x86-64 contract only (real `solidcore`, no GPU,
/// no window, no carrier); it is not visual/pixel/performance evidence, and it
/// says nothing about non-Linux modeler wiring.
#[test]
pub(crate) fn fillet_edge_rounds_one_real_box_edge_in_place() {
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
        "a unit box starts with six planar faces"
    );
    let before_undo = controller.application.history[&document].undo_depth();

    // The middle of the bottom edge `y = 1`, `z = 0`: the kernel's own unit
    // round contract uses this exact seed (`tests/fillet.rs`).
    let seed = p(0.5, 1.0, 0.0);
    let outcome =
        fillet_edge(&mut controller, body, seed).expect("the real kernel rounds a planar box edge");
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
            .any(|diagnostic| diagnostic.code == "filletedge.applied"),
        "the success is reported"
    );

    // The row keeps its identity: same entity id, same AcDb3dSolid type key.
    let entity = controller.application.workspace.documents[&document]
        .drawing
        .entity(body)
        .expect("the body row still exists");
    assert_eq!(entity.id, body, "the edit is in place");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");

    let after_brep = stored_brep(&controller, body);
    assert_eq!(face_count(&after_brep), 7, "six box faces plus the round");
    let cylinders: Vec<&cad_domain::BrepFace> = after_brep
        .shells
        .iter()
        .flat_map(|shell| &shell.faces)
        .filter(|face| matches!(face.surface, cad_domain::BrepSurface::Cylinder { .. }))
        .collect();
    assert_eq!(cylinders.len(), 1, "the round is exactly one cylinder");
    let cad_domain::BrepSurface::Cylinder { radius, .. } = cylinders[0].surface else {
        unreachable!("filtered to a cylinder")
    };
    assert!((radius - 0.1).abs() < 1e-9, "the radius survives: {radius}");
    assert_ne!(after_brep, before_brep);

    // MASSPROP on the stored result, through the real kernel seam.
    let measured = massprop_volume(&mut controller);
    let expected = 1.0 - (1.0 - std::f64::consts::FRAC_PI_4) * 0.1 * 0.1;
    let relative = (measured - expected).abs() / expected;
    assert!(
        relative <= 1e-6,
        "measured volume {measured:.15} against the closed form {expected:.15} \
         (relative {relative:.3e} > 1e-6)"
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

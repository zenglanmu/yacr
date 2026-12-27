//! Blind `EXTRUDECUT <depth>` geometry through the **real** `solidcore` modeler.
//!
//! `crates/cad-app/tests/extrude_cut_depth.rs` pins the command-layer cutter
//! arithmetic with a fake modeler; `solid_extrude_cut.rs` drills a real
//! through-all circle but only asserts the shape changed. This file closes the
//! gap for the real kernel: every blind direction/placement removes the exact
//! cylinder volume from the real box (measured through the kernel's
//! `MassProperties`), keeps the box bounds, records the blind depth in the
//! applied-history row, and survives undo and a snapshot round trip.
//!
//! **Evidence boundary**: Linux x86-64 contract only (real kernel, no GPU, no
//! window, no carrier). It is not visual/pixel/performance evidence.

use std::f64::consts::PI;
use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, PersistenceState, SelectionSet,
};
use cad_db::FeatureOperation;
use cad_domain::{
    CadError, EntityId, InstancePath, Point3, Revision, SelectionRef, SemanticGeometry, TaskStamp,
};
use cad_kernel_adapter::{execute_solid, SolidModeler, SolidOperation, SolidRequest};
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};

/// The 80 × 60 × 40 `BOX` the circle cuts into.
const BOX_VOLUME: f64 = 192_000.0;
/// The circle profile's radius (`(40, 30, z)` to `(55, 30, z)`).
const PROFILE_RADIUS: f64 = 15.0;
/// Mass integration requests `1e-6` relative accuracy; assert the same.
const VOLUME_RELATIVE_TOLERANCE: f64 = 1e-6;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn command(
    document: cad_domain::DocumentId,
    viewport: cad_domain::ViewportId,
    id: CommandId,
    payload: CommandPayload,
) -> Command {
    Command {
        schema_version: 1,
        id,
        document,
        viewport,
        payload,
    }
}

fn modeler_controller() -> HostController {
    let mut controller =
        HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    controller.application.set_solid_modeler(Some(modeler));
    controller
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));
    controller
}

fn execute(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        command(document, viewport, id, payload),
    )
}

/// One real 80 × 60 × 40 box (z = 0..40) and one real r = 15 circle profile in
/// the XY plane at `profile_z`, centred at (40, 30).
fn cut_fixture(profile_z: f64) -> (HostController, EntityId, EntityId) {
    let mut controller = modeler_controller();
    let box_out = execute(
        &mut controller,
        CommandId::Extended(ExtendedCommandId::Box),
        CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(80.0, 60.0, 40.0)]),
    )
    .expect("BOX");
    let body = EntityId(box_out.objects[0].0);
    let circle_out = execute(
        &mut controller,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![p(40.0, 30.0, profile_z), p(55.0, 30.0, profile_z)]),
    )
    .expect("CIRCLE");
    let profile = EntityId(circle_out.objects[0].0);
    (controller, body, profile)
}

fn select_for_cut(controller: &mut HostController, body: EntityId, profile: EntityId) {
    let document = controller.document_id;
    controller.session.selection =
        SelectionSet::from_refs([body, profile].into_iter().map(|entity| SelectionRef {
            document,
            entity,
            instance: InstancePath::default(),
            sub_element: None,
        }));
}

fn extrude_cut(
    controller: &mut HostController,
    payload: CommandPayload,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    execute(
        controller,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        payload,
    )
}

fn stored_brep(controller: &HostController, id: EntityId) -> cad_domain::BrepData {
    let entity = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity(id)
        .expect("the body row exists");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("entity {} is not a body", id.0);
    };
    body.exact_brep().expect("the body is exact").clone()
}

fn face_count(brep: &cad_domain::BrepData) -> usize {
    brep.shells.iter().map(|shell| shell.faces.len()).sum()
}

fn revision_of(controller: &HostController) -> Revision {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .revision()
}

/// Kernel `MassProperties` at density 1: volume and centroid of the stored body.
fn measure(controller: &HostController, id: EntityId) -> (f64, Point3) {
    let brep = stored_brep(controller, id);
    let modeler = SolidCoreModeler::new();
    let outcome = execute_solid(
        &modeler,
        &SolidRequest {
            stamp: TaskStamp::new(controller.document_id, 1),
            operation: SolidOperation::MassProperties {
                brep: &brep,
                density: 1.0,
            },
        },
        &|| false,
    )
    .expect("mass properties")
    .outcome;
    let Some(mass) = outcome.mass() else {
        panic!("no mass answer: {outcome:?}");
    };
    (mass.volume, mass.centroid)
}

fn display_bounds(controller: &HostController, id: EntityId) -> (Point3, Point3) {
    let entity = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity(id)
        .expect("the body row exists");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("entity {} is not a body", id.0);
    };
    let vertices = &body.display.mesh.vertices;
    let first = *vertices.first().expect("display mesh vertices");
    let mut min = first;
    let mut max = first;
    for vertex in vertices {
        min.x = min.x.min(vertex.x);
        min.y = min.y.min(vertex.y);
        min.z = min.z.min(vertex.z);
        max.x = max.x.max(vertex.x);
        max.y = max.y.max(vertex.y);
        max.z = max.z.max(vertex.z);
    }
    (min, max)
}

fn assert_near(actual: f64, expected: f64, context: &str) {
    let error = (actual - expected).abs();
    let relative = error / expected.abs();
    assert!(
        relative <= VOLUME_RELATIVE_TOLERANCE,
        "{context}: {actual} vs {expected} (absolute {error:e}, relative {relative:e})"
    );
}

fn assert_box_bounds(controller: &HostController, id: EntityId, context: &str) {
    let (min, max) = display_bounds(controller, id);
    for (label, actual, want) in [
        ("min.x", min.x, 0.0),
        ("min.y", min.y, 0.0),
        ("min.z", min.z, 0.0),
        ("max.x", max.x, 80.0),
        ("max.y", max.y, 60.0),
        ("max.z", max.z, 40.0),
    ] {
        assert!(
            (actual - want).abs() < 1e-6,
            "{context}: {label} {actual} vs {want}"
        );
    }
}

fn cylinder_volume(height: f64) -> f64 {
    PI * PROFILE_RADIUS * PROFILE_RADIUS * height
}

fn applied_history(controller: &HostController) -> &cad_app::FeatureHistoryRow {
    controller
        .session
        .feature_history
        .last()
        .expect("one applied feature row")
}

fn assert_blind_history(
    controller: &HostController,
    body: EntityId,
    profile: EntityId,
    depth: f64,
) {
    let row = applied_history(controller);
    assert_eq!(row.operation, FeatureOperation::BooleanSubtract);
    assert_eq!(row.target, body);
    assert_eq!(row.inputs, vec![profile]);
    assert_eq!(row.value, Some(depth), "the blind depth is recorded");
    assert!(!row.symmetric, "a blind cut is one-sided");
}

fn refusal(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

#[test]
fn bare_extrudecut_removes_the_full_cylinder_volume_through_the_real_box() {
    let (mut controller, body, profile) = cut_fixture(0.0);
    let (before_volume, _) = measure(&controller, body);
    assert_near(before_volume, BOX_VOLUME, "box baseline volume");
    let before_faces = face_count(&stored_brep(&controller, body));
    select_for_cut(&mut controller, body, profile);

    let outcome = extrude_cut(&mut controller, CommandPayload::None).expect("through-all cut");
    assert_eq!(outcome.objects, vec![cad_domain::ObjectId(body.0)]);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "extrudecut.applied"));

    let (volume, _) = measure(&controller, body);
    let expected = BOX_VOLUME - cylinder_volume(40.0);
    assert_near(volume, expected, "through-all hole volume");
    assert_box_bounds(&controller, body, "through-all cut");
    assert!(
        face_count(&stored_brep(&controller, body)) > before_faces,
        "the through hole adds faces"
    );
    let row = applied_history(&controller);
    assert_eq!(row.operation, FeatureOperation::BooleanSubtract);
    assert_eq!(row.target, body);
    assert_eq!(row.inputs, vec![profile]);
    assert_eq!(row.value, None, "through-all records no user depth");
    assert!(!row.symmetric);
}

#[test]
fn blind_depth_ten_cuts_ten_deep_from_a_bottom_profile() {
    let (mut controller, body, profile) = cut_fixture(0.0);
    let (before_volume, _) = measure(&controller, body);
    assert_near(before_volume, BOX_VOLUME, "box baseline volume");
    let before_brep = stored_brep(&controller, body);
    let before_faces = face_count(&before_brep);
    let before_revision = revision_of(&controller);
    let document = controller.document_id;
    let before_undo = controller.application.history[&document].undo_depth();
    select_for_cut(&mut controller, body, profile);

    let outcome =
        extrude_cut(&mut controller, CommandPayload::ExtrudeCutDepth(10.0)).expect("blind cut");
    assert_eq!(outcome.objects, vec![cad_domain::ObjectId(body.0)]);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "extrudecut.applied"),
        "the blind cut success is reported"
    );
    assert_eq!(
        revision_of(&controller),
        Revision(before_revision.0 + 1),
        "exactly one revision bump"
    );
    assert_eq!(
        controller.application.history[&document].undo_depth(),
        before_undo + 1,
        "exactly one undo entry"
    );

    let after_brep = stored_brep(&controller, body);
    assert_ne!(after_brep, before_brep, "the exact body changed");
    assert!(
        face_count(&after_brep) > before_faces,
        "the blind hole adds faces: {} -> {}",
        before_faces,
        face_count(&after_brep)
    );
    assert_box_bounds(&controller, body, "blind depth 10 from z=0");

    let (volume, centroid) = measure(&controller, body);
    let removed = cylinder_volume(10.0);
    let expected = BOX_VOLUME - removed;
    assert_near(volume, expected, "blind depth 10 volume");
    let expected_centroid_z = (before_volume * 20.0 - removed * 5.0) / expected;
    assert!(
        (centroid.z - expected_centroid_z).abs() < 1e-3,
        "bottom-cut centroid z {} vs {expected_centroid_z}",
        centroid.z
    );
    assert!(
        centroid.z > 20.0,
        "material removed below z=20 raises the centroid"
    );
    assert_blind_history(&controller, body, profile, 10.0);

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(
        stored_brep(&controller, body),
        before_brep,
        "one undo restores the uncut solid exactly"
    );
    let (volume, _) = measure(&controller, body);
    assert_near(volume, BOX_VOLUME, "volume after undo");
}

#[test]
fn blind_depths_reaching_or_passing_the_thickness_match_the_through_all_hole() {
    let (mut through_controller, through_body, through_profile) = cut_fixture(0.0);
    select_for_cut(&mut through_controller, through_body, through_profile);
    extrude_cut(&mut through_controller, CommandPayload::None).expect("through-all");
    let (through_volume, _) = measure(&through_controller, through_body);
    let expected = BOX_VOLUME - cylinder_volume(40.0);
    assert_near(through_volume, expected, "through-all reference volume");

    for depth in [40.0, 50.0] {
        let (mut controller, body, profile) = cut_fixture(0.0);
        select_for_cut(&mut controller, body, profile);
        let outcome = extrude_cut(&mut controller, CommandPayload::ExtrudeCutDepth(depth))
            .unwrap_or_else(|error| panic!("blind depth {depth}: {error:?}"));
        assert!(outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "extrudecut.applied"));
        let (volume, _) = measure(&controller, body);
        assert_near(volume, expected, &format!("blind depth {depth} volume"));
        assert_near(
            volume,
            through_volume,
            &format!("blind depth {depth} vs through-all"),
        );
        assert_box_bounds(&controller, body, &format!("blind depth {depth}"));
        assert_blind_history(&controller, body, profile, depth);
    }
}

#[test]
fn blind_cut_from_a_top_profile_extends_downward_into_the_box() {
    let (mut controller, body, profile) = cut_fixture(40.0);
    let (before_volume, _) = measure(&controller, body);
    select_for_cut(&mut controller, body, profile);

    let outcome =
        extrude_cut(&mut controller, CommandPayload::ExtrudeCutDepth(10.0)).expect("top blind cut");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "extrudecut.applied"));

    let (volume, centroid) = measure(&controller, body);
    let removed = cylinder_volume(10.0);
    let expected = BOX_VOLUME - removed;
    assert_near(volume, expected, "top-profile blind volume");
    let expected_centroid_z = (before_volume * 20.0 - removed * 35.0) / expected;
    assert!(
        (centroid.z - expected_centroid_z).abs() < 1e-3,
        "top-cut centroid z {} vs {expected_centroid_z}",
        centroid.z
    );
    assert!(
        centroid.z < 20.0,
        "material removed above z=20 lowers the centroid (direction -Z)"
    );
    assert_box_bounds(&controller, body, "blind depth 10 from z=40");
    assert_blind_history(&controller, body, profile, 10.0);
}

#[test]
fn a_profile_outside_the_box_cuts_only_the_overlap_depth() {
    // Profile at z=-5: the target centroid (z=20) is above it -> +Z, so the
    // cutter spans z=-5..5 and removes only the 5-deep overlap inside the box.
    // Profile at z=45: centroid below -> -Z, cutter spans 45..35 and removes the
    // top 5. Both keep the full 10-unit cutter but cut only what overlaps.
    for (profile_z, overlap_centroid_z, label) in [(-5.0, 2.5, "below"), (45.0, 37.5, "above")] {
        let (mut controller, body, profile) = cut_fixture(profile_z);
        let (before_volume, _) = measure(&controller, body);
        select_for_cut(&mut controller, body, profile);

        let outcome = extrude_cut(&mut controller, CommandPayload::ExtrudeCutDepth(10.0))
            .unwrap_or_else(|error| panic!("{label} profile: {error:?}"));
        assert!(
            outcome
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "extrudecut.applied"),
            "{label} profile reports success"
        );

        let (volume, centroid) = measure(&controller, body);
        let removed = cylinder_volume(5.0);
        let expected = BOX_VOLUME - removed;
        assert_near(volume, expected, &format!("{label} profile volume"));
        let expected_centroid_z = (before_volume * 20.0 - removed * overlap_centroid_z) / expected;
        assert!(
            (centroid.z - expected_centroid_z).abs() < 1e-3,
            "{label} profile centroid z {} vs {expected_centroid_z}",
            centroid.z
        );
        if profile_z < 0.0 {
            assert!(
                centroid.z > 20.0,
                "a below-box profile cuts the bottom overlap (+Z)"
            );
        } else {
            assert!(
                centroid.z < 20.0,
                "an above-box profile cuts the top overlap (-Z)"
            );
        }
        assert_box_bounds(&controller, body, &format!("{label} profile"));
        assert_blind_history(&controller, body, profile, 10.0);
    }
}

#[test]
fn a_blind_cut_keeps_its_volume_and_depth_history_through_a_snapshot() {
    let (mut controller, body, profile) = cut_fixture(0.0);
    select_for_cut(&mut controller, body, profile);
    extrude_cut(&mut controller, CommandPayload::ExtrudeCutDepth(10.0)).expect("blind cut");
    let (volume, _) = measure(&controller, body);
    let expected = BOX_VOLUME - cylinder_volume(10.0);
    assert_near(volume, expected, "blind cut before snapshot");

    let snapshot = controller.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    reopened
        .install_snapshot(&snapshot, PersistenceState::untitled(), Some("part".into()))
        .expect("install snapshot");
    reopened
        .application
        .set_solid_modeler(Some(Arc::new(SolidCoreModeler::new())));
    reopened
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));

    assert_eq!(reopened.session.feature_history.len(), 1);
    let row = &reopened.session.feature_history[0];
    assert_eq!(row.operation, FeatureOperation::BooleanSubtract);
    assert_eq!(row.target, body);
    assert_eq!(row.inputs, vec![profile]);
    assert_eq!(row.value, Some(10.0), "the blind depth survives save/open");
    assert!(!row.symmetric);

    let (reopened_volume, _) = measure(&reopened, body);
    assert_near(reopened_volume, expected, "reopened blind cut volume");
    assert_box_bounds(&reopened, body, "reopened blind cut");
}

#[test]
fn invalid_blind_depths_are_refused_before_any_kernel_write() {
    let (mut controller, body, profile) = cut_fixture(0.0);
    select_for_cut(&mut controller, body, profile);
    let before_brep = stored_brep(&controller, body);
    let before_revision = revision_of(&controller);
    let document = controller.document_id;
    let before_undo = controller.application.history[&document].undo_depth();
    let before_history = controller.session.feature_history.len();

    for depth in [0.0, -1.0, -0.001, f64::NAN, f64::INFINITY, 1_000_000.1] {
        let error = extrude_cut(&mut controller, CommandPayload::ExtrudeCutDepth(depth))
            .expect_err("an invalid blind depth is refused");
        let text = refusal(error);
        assert!(
            text.starts_with("extrudecut.depth_invalid:"),
            "depth {depth}: {text}"
        );
        assert_eq!(
            revision_of(&controller),
            before_revision,
            "no revision for depth {depth}"
        );
        assert_eq!(
            controller.application.history[&document].undo_depth(),
            before_undo,
            "no undo entry for depth {depth}"
        );
        assert_eq!(
            controller.session.feature_history.len(),
            before_history,
            "no applied feature for depth {depth}"
        );
        assert_eq!(
            stored_brep(&controller, body),
            before_brep,
            "the body is untouched for depth {depth}"
        );
    }
}

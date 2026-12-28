//! Downstream `BooleanSubtract` replay during feature-history rebuild:
//! a blind `EXTRUDECUT <depth>` keeps its recorded depth while a through-all
//! row keeps recomputing its reach from the current rebuilt body.
//!
//! A fake modeler pins the command-layer contract: the rebuilt cutter request's
//! distance, direction and profile placement. The real-kernel geometry of these
//! cuts is outside this fake-modeler file.

use std::sync::{Arc, Mutex};

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandOutcome, CommandPayload, ExtendedCommandId, FeatureEditInput,
    FeatureHistoryRow, PersistenceState, SelectionSet, ToolParameter, ToolValue,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell,
    BrepSurface, CadError, CadResult, Completeness, DatabaseId, EntityId, InstancePath, LayerId,
    Mesh, ObjectId, Point3, Precision, Registration, Revision, SelectionRef, SemanticGeometry,
    SpaceId,
};
use cad_kernel_adapter::{
    BooleanOp, ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, SolidResult,
};

const LINE_A: u128 = 940;
const LINE_B: u128 = 941;
const LINE_C: u128 = 942;
const LINE_D: u128 = 943;
const TARGET: u128 = 950;
const TARGET_TOP: f64 = 20.0;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn vsub(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}

fn vcross(a: Point3, b: Point3) -> Point3 {
    p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn vlen(v: Point3) -> f64 {
    (v.x * v.x + v.y * v.y + v.z * v.z).sqrt()
}

fn unit(v: Point3) -> Point3 {
    let length = vlen(v);
    if length > 1e-12 {
        p(v.x / length, v.y / length, v.z / length)
    } else {
        p(0.0, 0.0, 0.0)
    }
}

fn plane_face(id: u32, cycle: &[Point3]) -> BrepFace {
    let origin = cycle[0];
    let u_dir = cycle
        .iter()
        .map(|corner| unit(vsub(*corner, origin)))
        .find(|direction| vlen(*direction) > 0.0)
        .unwrap_or(p(1.0, 0.0, 0.0));
    let normal = unit(vcross(vsub(cycle[1], origin), vsub(cycle[2], origin)));
    let edges = (0..cycle.len())
        .map(|i| BrepCurve::Line {
            start: cycle[i],
            end: cycle[(i + 1) % cycle.len()],
        })
        .collect();
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop { edges }],
        tolerance: None,
        domain: None,
    }
}

/// A closed planar box `[0,2] × [0,3] × [0,z_top]`.
fn box_brep(z_top: f64) -> BrepData {
    let corners = [
        p(0.0, 0.0, 0.0),
        p(2.0, 0.0, 0.0),
        p(2.0, 3.0, 0.0),
        p(0.0, 3.0, 0.0),
        p(0.0, 0.0, z_top),
        p(2.0, 0.0, z_top),
        p(2.0, 3.0, z_top),
        p(0.0, 3.0, z_top),
    ];
    let cycles: [&[usize]; 6] = [
        &[0, 3, 2, 1],
        &[4, 5, 6, 7],
        &[0, 1, 5, 4],
        &[1, 2, 6, 5],
        &[2, 3, 7, 6],
        &[3, 0, 4, 7],
    ];
    let faces = cycles
        .iter()
        .enumerate()
        .map(|(id, cycle)| {
            let points: Vec<Point3> = cycle.iter().map(|&index| corners[index]).collect();
            plane_face(id as u32, &points)
        })
        .collect();
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}

fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line { start, end },
        draw_order: id as i64,
    }
}

/// A 2 × 3 rectangle at `z`, as four LINE rows.
fn rectangle(z: f64) -> Vec<DbEntity> {
    vec![
        line(LINE_A, p(0.0, 0.0, z), p(2.0, 0.0, z)),
        line(LINE_B, p(2.0, 0.0, z), p(2.0, 3.0, z)),
        line(LINE_C, p(2.0, 3.0, z), p(0.0, 3.0, z)),
        line(LINE_D, p(0.0, 3.0, z), p(0.0, 0.0, z)),
    ]
}

fn target_entity() -> DbEntity {
    let brep = box_brep(TARGET_TOP);
    let vertices = vec![
        p(0.0, 0.0, 0.0),
        p(2.0, 0.0, 0.0),
        p(2.0, 3.0, 0.0),
        p(0.0, 3.0, 0.0),
        p(0.0, 0.0, TARGET_TOP),
        p(2.0, 0.0, TARGET_TOP),
        p(2.0, 3.0, TARGET_TOP),
        p(0.0, 3.0, TARGET_TOP),
    ];
    DbEntity {
        object: DbObject {
            id: ObjectId(TARGET),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(TARGET),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Solid,
            exact: BodyExact::Exact(Box::new(brep)),
            display: BodyDisplay {
                mesh: Mesh {
                    vertices,
                    triangles: Vec::new(),
                    normals: Vec::new(),
                    face_sources: Vec::new(),
                    colors: Vec::new(),
                    uvs: Vec::new(),
                    texture: None,
                    pbr: None,
                },
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        })),
        draw_order: TARGET as i64,
    }
}

fn database(profile_z: f64) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    for entity in rectangle(profile_z) {
        builder.insert_entity(entity).expect("profile line");
    }
    builder.insert_entity(target_entity()).expect("target body");
    builder.finish().expect("database")
}

#[derive(Debug, Clone, PartialEq)]
enum CutCall {
    Extrude {
        curves: usize,
        direction: Point3,
        distance: f64,
        profile: Vec<BrepCurve>,
    },
    Subtract,
}

struct FakeCutModeler {
    calls: Arc<Mutex<Vec<CutCall>>>,
}

impl SolidModeler for FakeCutModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.fake-extrude-cut-rebuild".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["extrude.profile".into(), "booleans".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
            booleans: true,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: true,
            revolve_profile: true,
            fillet: false,
            shell: false,
            nurbs: false,
        }
    }

    fn execute(
        &self,
        request: &SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<SolidResult> {
        let (call, z_top) = match request.operation {
            SolidOperation::ExtrudeProfile {
                profile,
                direction,
                distance,
            } => (
                CutCall::Extrude {
                    curves: profile.len(),
                    direction,
                    distance,
                    profile: profile.to_vec(),
                },
                // The fake body spans z in [0, |distance|], matching a +Z
                // extrusion of that length from the profile plane at z = 0.
                // Direct-history direction fixtures choose the profile height
                // independently of the fake base body's z extent.
                distance.abs(),
            ),
            SolidOperation::Boolean { op, .. } => {
                assert_eq!(op, BooleanOp::Subtract, "EXTRUDECUT must subtract");
                (CutCall::Subtract, 1.0)
            }
            ref other => panic!("unexpected solid operation: {other:?}"),
        };
        self.calls.lock().unwrap().push(call);
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: box_brep(z_top),
                diagnostics: Vec::new(),
            }),
        })
    }
}

fn fixture(profile_z: f64) -> (HostController, Arc<Mutex<Vec<CutCall>>>) {
    let mut controller =
        HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database(profile_z));
    let calls = Arc::new(Mutex::new(Vec::new()));
    controller
        .application
        .set_solid_modeler(Some(Arc::new(FakeCutModeler {
            calls: calls.clone(),
        })));
    (controller, calls)
}

fn ref_of(controller: &HostController, entity: u128) -> SelectionRef {
    SelectionRef {
        document: controller.document_id,
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn select(controller: &mut HostController, entities: &[u128]) {
    let refs: Vec<SelectionRef> = entities
        .iter()
        .map(|&entity| ref_of(controller, entity))
        .collect();
    controller.session.selection = SelectionSet::from_refs(refs);
}

fn dispatch(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        Command {
            schema_version: 1,
            id,
            document,
            viewport,
            payload,
        },
    )
}

fn extrude(controller: &mut HostController, refs: Vec<SelectionRef>) -> CadResult<CommandOutcome> {
    dispatch(
        controller,
        CommandId::Extended(ExtendedCommandId::Extrude),
        CommandPayload::ProfileRefs(refs),
    )
}

fn extrudecut(
    controller: &mut HostController,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    dispatch(
        controller,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        payload,
    )
}

fn feature_edit(
    controller: &mut HostController,
    order: u32,
    value: f64,
) -> CadResult<CommandOutcome> {
    dispatch(
        controller,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(FeatureEditInput {
            order,
            value,
            mode: None,
        }),
    )
}

fn revision(controller: &HostController) -> Revision {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .revision()
}

fn undo_depth(controller: &HostController) -> usize {
    let document = controller.document_id;
    controller
        .application
        .history
        .get(&document)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn stored_entity(controller: &HostController) -> DbEntity {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity(EntityId(TARGET))
        .cloned()
        .expect("the target row exists")
}

fn refusal(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

fn inputs() -> Vec<EntityId> {
    [LINE_A, LINE_B, LINE_C, LINE_D]
        .into_iter()
        .map(EntityId)
        .collect()
}

/// A hand-built applied chain: base EXTRUDE on `TARGET` followed by one
/// `BooleanSubtract` row whose `value` is the blind depth (`Some`) or
/// through-all (`None`).
fn history_chain(profile_z: f64, cut: Option<f64>) -> (HostController, Arc<Mutex<Vec<CutCall>>>) {
    let (mut controller, calls) = fixture(profile_z);
    controller.session.feature_history = vec![
        FeatureHistoryRow {
            order: 0,
            operation: cad_db::FeatureOperation::Extrude,
            target: EntityId(TARGET),
            inputs: inputs(),
            value: Some(20.0),
            suppressed: false,
            symmetric: false,
            opening: None,
            loft_closed: None,
            sweep_twist: None,
            sweep_twist_law: None,
        },
        FeatureHistoryRow {
            order: 1,
            operation: cad_db::FeatureOperation::BooleanSubtract,
            target: EntityId(TARGET),
            inputs: inputs(),
            value: cut,
            suppressed: false,
            symmetric: false,
            opening: None,
            loft_closed: None,
            sweep_twist: None,
            sweep_twist_law: None,
        },
    ];
    (controller, calls)
}

/// A hand-built applied chain: base EXTRUDE on `TARGET` followed by one
/// `Shell` row with the recorded wall value.
fn shell_chain(profile_z: f64, wall: Option<f64>) -> (HostController, Arc<Mutex<Vec<CutCall>>>) {
    let (mut controller, calls) = fixture(profile_z);
    controller.session.feature_history = vec![
        FeatureHistoryRow {
            order: 0,
            operation: cad_db::FeatureOperation::Extrude,
            target: EntityId(TARGET),
            inputs: inputs(),
            value: Some(20.0),
            suppressed: false,
            symmetric: false,
            opening: None,
            loft_closed: None,
            sweep_twist: None,
            sweep_twist_law: None,
        },
        FeatureHistoryRow {
            order: 1,
            operation: cad_db::FeatureOperation::Shell,
            target: EntityId(TARGET),
            inputs: inputs(),
            value: wall,
            suppressed: false,
            symmetric: false,
            opening: None,
            loft_closed: None,
            sweep_twist: None,
            sweep_twist_law: None,
        },
    ];
    (controller, calls)
}

fn extract_cutter(calls: &[CutCall], index: usize) -> (f64, Point3, Vec<BrepCurve>) {
    let CutCall::Extrude {
        distance,
        direction,
        profile,
        ..
    } = &calls[index]
    else {
        panic!("call {index} must be an extrusion: {calls:?}");
    };
    (*distance, *direction, profile.clone())
}

/// A real applied chain built by the commands themselves: EXTRUDE 20 then
/// EXTRUDECUT 5 on the new body.
fn applied_blind_chain() -> (HostController, Arc<Mutex<Vec<CutCall>>>, u128) {
    let (mut controller, calls) = fixture(0.0);
    controller
        .session
        .set_tool_parameter(ToolParameter::ExtrudeDistance, ToolValue::Number(20.0))
        .expect("the distance is a legal stored value");
    let profile: Vec<SelectionRef> = [LINE_A, LINE_B, LINE_C, LINE_D]
        .iter()
        .map(|&id| ref_of(&controller, id))
        .collect();
    let outcome = extrude(&mut controller, profile).expect("the base extrude runs");
    let target = outcome.objects[0].0;
    select(&mut controller, &[LINE_A, LINE_B, LINE_C, LINE_D, target]);
    extrudecut(&mut controller, CommandPayload::ExtrudeCutDepth(5.0)).expect("the blind cut runs");
    (controller, calls, target)
}

#[test]
fn editing_the_base_replays_a_downstream_blind_cut_at_its_depth() {
    let (mut controller, calls) = history_chain(0.0, Some(5.0));
    feature_edit(&mut controller, 0, 30.0).expect("the base rebuilds");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base + cutter + subtract: {calls:?}");
    assert_eq!(calls[2], CutCall::Subtract);
    let (base_distance, _, _) = extract_cutter(&calls, 0);
    assert!((base_distance - 30.0).abs() < 1e-9, "base {base_distance}");
    let (distance, direction, profile) = extract_cutter(&calls, 1);
    assert!(
        (distance - 5.0).abs() < 1e-9,
        "the blind cut must keep its recorded depth 5, got {distance}"
    );
    assert!(
        (direction.z - 1.0).abs() < 1e-9,
        "the rebuilt body spans z in [0, 30], above the z=0 profile: {direction:?}"
    );
    assert!(
        profile.iter().all(|curve| matches!(
            curve,
            BrepCurve::Line { start, .. } if start.z.abs() < 1e-9
        )),
        "a blind cutter starts on the profile plane and must not be centered"
    );
    let row = &controller.session.feature_history[1];
    assert_eq!(
        row.value,
        Some(5.0),
        "the history row keeps the blind depth"
    );
    assert!(!row.symmetric, "a blind cut stays one-sided");
}

#[test]
fn editing_the_base_recomputes_a_downstream_through_all_cut() {
    let (mut controller, calls) = history_chain(0.0, None);
    feature_edit(&mut controller, 0, 30.0).expect("the base rebuilds");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base + cutter + subtract: {calls:?}");
    assert_eq!(calls[2], CutCall::Subtract);
    let (base_distance, _, _) = extract_cutter(&calls, 0);
    assert!((base_distance - 30.0).abs() < 1e-9, "base {base_distance}");
    let (distance, direction, _) = extract_cutter(&calls, 1);
    // The fake base body spans z in [0, 30]; the profile sits at z = 0, so the
    // margin is max(30 * 0.25, 1) = 7.5 and the through-all reach is 30 + 7.5.
    assert!(
        (distance - 37.5).abs() < 1e-9,
        "the through-all reach must be recomputed from the current body, got {distance}"
    );
    assert!(
        (direction.z - 1.0).abs() < 1e-9,
        "the profile is below the target centroid: {direction:?}"
    );
    assert_eq!(
        controller.session.feature_history[1].value, None,
        "a through-all row must stay through-all for the next rebuild"
    );
}

#[test]
fn a_blind_cut_chooses_its_direction_from_the_rebuilt_body_centroid() {
    // The profile plane sits at z = 12; the fake base body spans z in
    // [0, new_base], so the centroid is 15 for a 30-thick base (above the
    // plane, +Z) and 7.5 for a 15-thick base (below the plane, -Z).
    for (new_base, expected_z) in [(30.0, 1.0), (15.0, -1.0)] {
        let (mut controller, calls) = history_chain(12.0, Some(5.0));
        feature_edit(&mut controller, 0, new_base).expect("the base rebuilds");
        let calls = calls.lock().unwrap().clone();
        assert_eq!(calls.len(), 3, "base + cutter + subtract: {calls:?}");
        let (distance, direction, profile) = extract_cutter(&calls, 1);
        assert!(
            (distance - 5.0).abs() < 1e-9,
            "base {new_base}: blind depth {distance}"
        );
        assert!(
            (direction.z - expected_z).abs() < 1e-9,
            "base {new_base}: centroid side must pick {expected_z}, got {direction:?}"
        );
        assert!(
            profile.iter().all(|curve| matches!(
                curve,
                BrepCurve::Line { start, .. } if (start.z - 12.0).abs() < 1e-9
            )),
            "base {new_base}: the blind cutter starts on the z=12 profile plane"
        );
    }
}

#[test]
fn invalid_recorded_blind_depths_are_refused_without_writing() {
    for bad in [-1.0, 0.0, f64::NAN, f64::INFINITY, 1_000_000.1] {
        let (mut controller, calls) = history_chain(0.0, Some(bad));
        let before_geometry = stored_entity(&controller).geometry;
        let before_revision = revision(&controller);
        let before_undo = undo_depth(&controller);
        let error = feature_edit(&mut controller, 0, 30.0)
            .expect_err("an invalid recorded blind depth is refused");
        let text = refusal(error);
        assert!(
            text.starts_with("extrudecut.depth_invalid:"),
            "{bad}: {text}"
        );
        assert_eq!(
            revision(&controller),
            before_revision,
            "{bad} must not write a revision"
        );
        assert_eq!(
            undo_depth(&controller),
            before_undo,
            "{bad} must not push undo"
        );
        assert_eq!(
            stored_entity(&controller).geometry,
            before_geometry,
            "{bad} must not change the body"
        );
        assert_eq!(
            controller.session.feature_history[1]
                .value
                .map(f64::to_bits),
            Some(bad.to_bits()),
            "{bad} keeps the recorded row"
        );
        let calls = calls.lock().unwrap().clone();
        assert_eq!(
            calls.len(),
            1,
            "{bad}: only the base extrusion ran before refusing"
        );
    }
}

#[test]
fn editing_a_cut_row_validates_the_depth_before_the_kernel() {
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, 1_000_000.1] {
        let (mut controller, calls) = history_chain(0.0, Some(5.0));
        let before_geometry = stored_entity(&controller).geometry;
        let before_revision = revision(&controller);
        let before_undo = undo_depth(&controller);
        let before_history = controller.session.feature_history.clone();
        let error =
            feature_edit(&mut controller, 1, bad).expect_err("an invalid cut edit is refused");
        let text = refusal(error);
        assert!(text.starts_with("feature.edit_value:"), "{bad}: {text}");
        assert_eq!(
            revision(&controller),
            before_revision,
            "{bad} must not write a revision"
        );
        assert_eq!(
            undo_depth(&controller),
            before_undo,
            "{bad} must not push undo"
        );
        assert_eq!(
            stored_entity(&controller).geometry,
            before_geometry,
            "{bad} must not change the body"
        );
        assert_eq!(
            controller.session.feature_history, before_history,
            "{bad} must not change the history"
        );
        assert!(
            calls.lock().unwrap().is_empty(),
            "{bad}: the edit value is refused before the kernel runs"
        );
    }

    let (mut controller, calls) = history_chain(0.0, Some(5.0));
    feature_edit(&mut controller, 1, 1_000_000.0).expect("the upper bound is inclusive");
    assert_eq!(
        controller.session.feature_history[1].value,
        Some(1_000_000.0),
        "the edited cut row keeps the accepted bound"
    );
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base + cutter + subtract: {calls:?}");
    let (distance, direction, _) = extract_cutter(&calls, 1);
    assert!(
        (distance - 1_000_000.0).abs() < 1e-9,
        "cutter depth {distance}"
    );
    assert!((direction.z - 1.0).abs() < 1e-9, "{direction:?}");
    assert_eq!(calls[2], CutCall::Subtract);
}

#[test]
fn editing_a_shell_row_validates_the_wall_before_the_kernel() {
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, 1_000_000.1] {
        let (mut controller, calls) = shell_chain(0.0, Some(2.0));
        let before_geometry = stored_entity(&controller).geometry;
        let before_revision = revision(&controller);
        let before_undo = undo_depth(&controller);
        let before_history = controller.session.feature_history.clone();
        let error =
            feature_edit(&mut controller, 1, bad).expect_err("an invalid shell edit is refused");
        let text = refusal(error);
        assert!(text.starts_with("feature.edit_value:"), "{bad}: {text}");
        assert!(
            text.contains("the shell wall must be finite, positive and at most 1000000"),
            "{bad}: {text}"
        );
        assert_eq!(
            revision(&controller),
            before_revision,
            "{bad} must not write a revision"
        );
        assert_eq!(
            undo_depth(&controller),
            before_undo,
            "{bad} must not push undo"
        );
        assert_eq!(
            stored_entity(&controller).geometry,
            before_geometry,
            "{bad} must not change the body"
        );
        assert_eq!(
            controller.session.feature_history, before_history,
            "{bad} must not change the history"
        );
        assert!(
            calls.lock().unwrap().is_empty(),
            "{bad}: the edit value is refused before the kernel runs"
        );
    }

    // The upper bound itself passes validation: the rebuild starts (the base
    // extrusion runs) and only the fake box's geometry refuses a 1e6 wall.
    let (mut controller, calls) = shell_chain(0.0, Some(2.0));
    let before_revision = revision(&controller);
    let before_undo = undo_depth(&controller);
    let before_history = controller.session.feature_history.clone();
    let error = feature_edit(&mut controller, 1, 1_000_000.0)
        .expect_err("a 1e6 wall does not fit the fake box");
    let text = refusal(error);
    assert!(text.starts_with("shell.wall_too_large:"), "{text}");
    assert!(!text.starts_with("feature.edit_value:"), "{text}");
    assert_eq!(
        revision(&controller),
        before_revision,
        "the failed rebuild must not write a revision"
    );
    assert_eq!(
        undo_depth(&controller),
        before_undo,
        "the failed rebuild must not push undo"
    );
    assert_eq!(
        controller.session.feature_history, before_history,
        "the failed rebuild must not change the history"
    );
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        1,
        "validation accepts 1e6 and only the base extrusion runs: {calls:?}"
    );
}

#[test]
fn an_applied_blind_cut_replays_after_feature_editing_its_base() {
    let (mut controller, calls, target) = applied_blind_chain();
    assert_eq!(controller.session.feature_history.len(), 2);
    let row = &controller.session.feature_history[1];
    assert_eq!(row.operation, cad_db::FeatureOperation::BooleanSubtract);
    assert_eq!(row.value, Some(5.0), "EXTRUDECUT 5 records its blind depth");
    assert!(!row.symmetric);
    calls.lock().unwrap().clear();
    let outcome = feature_edit(&mut controller, 0, 30.0).expect("the base rebuilds");
    assert_eq!(outcome.objects, vec![ObjectId(target)]);
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base + cutter + subtract: {calls:?}");
    let (base_distance, _, _) = extract_cutter(&calls, 0);
    assert!((base_distance - 30.0).abs() < 1e-9, "base {base_distance}");
    let (distance, direction, _) = extract_cutter(&calls, 1);
    assert!(
        (distance - 5.0).abs() < 1e-9,
        "the applied blind cut keeps depth 5, got {distance}"
    );
    assert!((direction.z - 1.0).abs() < 1e-9, "{direction:?}");
    assert_eq!(calls[2], CutCall::Subtract);
    assert_eq!(controller.session.feature_history[0].value, Some(30.0));
    assert_eq!(controller.session.feature_history[1].value, Some(5.0));
}

#[test]
fn a_saved_blind_cut_still_rebuilds_blind_after_reopen() {
    let (controller, setup_calls, _target) = applied_blind_chain();
    let snapshot = controller.snapshot_document().expect("snapshot");
    assert_eq!(setup_calls.lock().unwrap().len(), 3, "setup chain ran");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    reopened
        .install_snapshot(&snapshot, PersistenceState::untitled(), Some("part".into()))
        .expect("install snapshot");
    assert_eq!(reopened.session.feature_history.len(), 2);
    assert_eq!(
        reopened.session.feature_history[1].operation,
        cad_db::FeatureOperation::BooleanSubtract
    );
    assert_eq!(reopened.session.feature_history[1].value, Some(5.0));
    let calls = Arc::new(Mutex::new(Vec::new()));
    reopened
        .application
        .set_solid_modeler(Some(Arc::new(FakeCutModeler {
            calls: calls.clone(),
        })));
    feature_edit(&mut reopened, 0, 30.0).expect("the reopened base rebuilds");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base + cutter + subtract: {calls:?}");
    let (base_distance, _, _) = extract_cutter(&calls, 0);
    assert!((base_distance - 30.0).abs() < 1e-9, "base {base_distance}");
    let (distance, direction, _) = extract_cutter(&calls, 1);
    assert!(
        (distance - 5.0).abs() < 1e-9,
        "the reopened blind cut keeps depth 5, got {distance}"
    );
    assert!((direction.z - 1.0).abs() < 1e-9, "{direction:?}");
    assert_eq!(calls[2], CutCall::Subtract);
    assert_eq!(reopened.session.feature_history[1].value, Some(5.0));
}

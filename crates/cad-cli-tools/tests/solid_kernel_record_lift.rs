//! Kernel records kept on solidcore results, and the next lift they serve.
//!
//! Round 168 found that a boolean result could not be measured (or booleans a
//! second time) because the neutral writer re-derived a record whose uses were
//! not in solidcore's canonical order. Keeping the kernel's own record with a
//! **single unplaced shell** fixes that; multi-shell and placed results must not
//! carry one (their next lift keeps the existing refusal/recompute path).
//!
//! This file is the real-kernel contract for that behaviour:
//!
//! - A: the user-visible `MASSPROP` command after a blind `EXTRUDECUT`;
//! - B: `ExtrudeProfile`, `Fillet`, `Chamfer` and `OffsetFace` results keep the
//!   record and their next `MassProperties` lift still matches the closed form;
//! - C: an `EXTRUDE` body's record survives a snapshot install and measures the
//!   same volume after reopen;
//! - D: a multi-shell result stays record-free (the crate unit test
//!   `ops::tests::keep_record_writes_only_for_a_single_unplaced_shell`, plus the
//!   existing `solid_boolean_multi_shell` integration test).
//!
//! **Evidence boundary**: Linux x86-64 contract only (real `solidcore`, no GPU,
//! no window, no carrier). It is not visual/pixel/performance evidence and says
//! nothing about non-Linux modeler wiring.

use std::f64::consts::PI;
use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, PersistenceState, SelectionSet,
    ToolParameter, ToolValue,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    BrepCurve, BrepData, DatabaseId, DocumentId, EntityId, InstancePath, LayerId, ObjectId, Point3,
    Revision, SelectionRef, SemanticGeometry, SpaceId, TaskStamp,
};
use cad_kernel_adapter::{
    execute_solid, PrimitiveSpec, SolidEdgeSelector, SolidFaceSelector, SolidModeler,
    SolidOperation, SolidOutcome, SolidRequest,
};
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};

/// Mass integration requests `1e-6` relative accuracy; assert the same.
const VOLUME_RELATIVE_TOLERANCE: f64 = 1e-6;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn command(
    document: DocumentId,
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

fn select_bodies(controller: &mut HostController, ids: &[EntityId]) {
    let document = controller.document_id;
    controller.session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document,
        entity: *id,
        instance: InstancePath::default(),
        sub_element: None,
    }));
}

fn stored_brep(controller: &HostController, id: EntityId) -> BrepData {
    let entity = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity(id)
        .expect("the body row exists");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("entity {} is not a body", id.0);
    };
    body.exact_brep().expect("the body is exact").clone()
}

fn assert_near(actual: f64, expected: f64, context: &str) {
    let error = (actual - expected).abs();
    let relative = error / expected.abs();
    assert!(
        relative <= VOLUME_RELATIVE_TOLERANCE,
        "{context}: {actual} vs {expected} (absolute {error:e}, relative {relative:e})"
    );
}

/// Run `MASSPROP` on one stored body and return its `massprop.object` row.
fn massprop_row(controller: &mut HostController, body: EntityId) -> cad_domain::Diagnostic {
    select_bodies(controller, &[body]);
    let outcome = execute(controller, CommandId::MassProp, CommandPayload::None)
        .unwrap_or_else(|error| panic!("MASSPROP must not refuse the body: {error:?}"));
    assert!(
        !outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code.starts_with("massprop.body_")),
        "MASSPROP must not report a body refusal: {:?}",
        outcome.diagnostics
    );
    let row = outcome
        .diagnostics
        .into_iter()
        .find(|diagnostic| diagnostic.code == "massprop.object")
        .unwrap_or_else(|| panic!("no massprop.object row"));
    assert_eq!(
        row.object.map(|object| object.0),
        Some(body.0),
        "the report belongs to the selected body"
    );
    row
}

/// The volume the `massprop.object` message printed for one body.
fn massprop_volume(controller: &mut HostController, body: EntityId) -> f64 {
    parse_volume(&massprop_row(controller, body).message)
}

fn parse_volume(text: &str) -> f64 {
    let start = text
        .find("volume=")
        .unwrap_or_else(|| panic!("no volume in the massprop row: {text}"))
        + "volume=".len();
    let rest = &text[start..];
    let end = rest
        .find(' ')
        .unwrap_or_else(|| panic!("the volume is not terminated: {text}"));
    rest[..end]
        .parse()
        .unwrap_or_else(|error| panic!("volume {:?} is not a number: {error}", &rest[..end]))
}

fn run_direct(modeler: &SolidCoreModeler, operation: SolidOperation<'_>) -> SolidOutcome {
    execute_solid(
        modeler,
        &SolidRequest {
            stamp: TaskStamp::new(DocumentId(1), 1),
            operation,
        },
        &|| false,
    )
    .expect("the request validates")
    .outcome
}

fn measure_direct(modeler: &SolidCoreModeler, brep: &BrepData) -> f64 {
    let outcome = run_direct(
        modeler,
        SolidOperation::MassProperties { brep, density: 1.0 },
    );
    let mass = outcome.mass().expect("mass properties");
    mass.volume
}

fn direct_body(outcome: SolidOutcome, context: &str) -> BrepData {
    outcome
        .body()
        .unwrap_or_else(|| panic!("{context}: no body product: {outcome:?}"))
        .clone()
}

fn line_entity(id: u128, a: [f64; 3], b: [f64; 3]) -> DbEntity {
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
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: a[0],
                y: a[1],
                z: a[2],
            },
            end: Point3 {
                x: b[0],
                y: b[1],
                z: b[2],
            },
        },
        draw_order: id as i64,
    }
}

/// A: the user-visible `MASSPROP` command measures the body after a real blind
/// `EXTRUDECUT`. Before the kernel record was kept this failed with
/// `massprop.body_not_liftable` (`portable B-rep: edge's primary use is not its
/// first`), which is the round-168 defect.
#[test]
fn massprop_command_measures_a_real_blind_extrudecut_body() {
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
        CommandPayload::Points(vec![p(40.0, 30.0, 0.0), p(55.0, 30.0, 0.0)]),
    )
    .expect("CIRCLE");
    let profile = EntityId(circle_out.objects[0].0);

    let document = controller.document_id;
    controller.session.selection =
        SelectionSet::from_refs([body, profile].into_iter().map(|entity| SelectionRef {
            document,
            entity,
            instance: InstancePath::default(),
            sub_element: None,
        }));
    let cut = execute(
        &mut controller,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        CommandPayload::ExtrudeCutDepth(10.0),
    )
    .expect("blind cut starts and commits");
    assert!(
        cut.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "extrudecut.applied"),
        "the blind cut succeeded"
    );

    let brep = stored_brep(&controller, body);
    assert!(
        brep.kernel_record.is_some(),
        "the single-shell boolean result keeps its kernel record"
    );

    let expected = 192_000.0 - PI * 15.0 * 15.0 * 10.0;
    let row = massprop_row(&mut controller, body);
    assert!(
        !row.message.contains("body_not_liftable"),
        "the body is liftable: {}",
        row.message
    );
    let volume = parse_volume(&row.message);
    assert_near(volume, expected, "MASSPROP volume after EXTRUDECUT 10");
}

/// B: each of the other record-keeping operators still measures its result on
/// the next lift, against its closed-form volume.
#[test]
fn extrude_fillet_chamfer_and_offset_results_keep_their_record_and_measure() {
    let modeler = SolidCoreModeler::new();

    // A 20 × 10 rectangle in z = 0 extruded 5: V = 200 × 5 = 1000.
    let profile = vec![
        BrepCurve::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(20.0, 0.0, 0.0),
        },
        BrepCurve::Line {
            start: p(20.0, 0.0, 0.0),
            end: p(20.0, 10.0, 0.0),
        },
        BrepCurve::Line {
            start: p(20.0, 10.0, 0.0),
            end: p(0.0, 10.0, 0.0),
        },
        BrepCurve::Line {
            start: p(0.0, 10.0, 0.0),
            end: p(0.0, 0.0, 0.0),
        },
    ];
    let extruded = direct_body(
        run_direct(
            &modeler,
            SolidOperation::ExtrudeProfile {
                profile: &profile,
                direction: p(0.0, 0.0, 1.0),
                distance: 5.0,
            },
        ),
        "extrude profile",
    );
    assert!(
        extruded.kernel_record.is_some(),
        "the extrusion result keeps its kernel record"
    );
    assert_near(
        measure_direct(&modeler, &extruded),
        1000.0,
        "extrude profile volume",
    );

    // A 20³ cube's authored box carries no record of its own; it is the input.
    let cube = direct_body(
        run_direct(
            &modeler,
            SolidOperation::Primitive {
                spec: PrimitiveSpec::Box {
                    origin: p(0.0, 0.0, 0.0),
                    length: 20.0,
                    width: 20.0,
                    height: 20.0,
                },
            },
        ),
        "cube",
    );

    // Round the middle of one 20-unit edge, r = 2:
    // V = 20³ − (1 − π/4)·r²·20 = 8000 − (4 − π)·20.
    let rounded = direct_body(
        run_direct(
            &modeler,
            SolidOperation::Fillet {
                brep: &cube,
                selector: SolidEdgeSelector::NearestToPoint(p(10.0, 20.0, 0.0)),
                radius: 2.0,
            },
        ),
        "fillet",
    );
    assert!(
        rounded.kernel_record.is_some(),
        "the fillet result keeps its kernel record"
    );
    assert_near(
        measure_direct(&modeler, &rounded),
        8000.0 - (4.0 - PI) * 20.0,
        "fillet volume",
    );

    // Chamfer one 20-unit top edge by 2 × 2: V = 20³ − (2·2/2)·20 = 7960.
    let chamfered = direct_body(
        run_direct(
            &modeler,
            SolidOperation::Chamfer {
                brep: &cube,
                selector: SolidEdgeSelector::NearestToPoint(p(10.0, 0.0, 20.0)),
                distance: 2.0,
                second: None,
            },
        ),
        "chamfer",
    );
    assert!(
        chamfered.kernel_record.is_some(),
        "the chamfer result keeps its kernel record"
    );
    assert_near(
        measure_direct(&modeler, &chamfered),
        8000.0 - 40.0,
        "chamfer volume",
    );

    // Pull the 20 × 20 top face out by 5: V = 20 · 20 · 25 = 10000.
    let offset = direct_body(
        run_direct(
            &modeler,
            SolidOperation::OffsetFace {
                brep: &cube,
                selector: SolidFaceSelector::NearestToPoint(p(10.0, 10.0, 20.0)),
                distance: 5.0,
            },
        ),
        "offset face",
    );
    assert!(
        offset.kernel_record.is_some(),
        "the face-offset result keeps its kernel record"
    );
    assert_near(
        measure_direct(&modeler, &offset),
        10_000.0,
        "offset face volume",
    );
}

/// C: an `EXTRUDE` body persists its kernel record through a snapshot install.
#[test]
fn an_extrude_body_keeps_its_record_and_volume_through_a_snapshot() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer 0");
    // A 20 × 10 closed rectangle in z = 0.
    for (index, (a, b)) in [
        ([0.0, 0.0, 0.0], [20.0, 0.0, 0.0]),
        ([20.0, 0.0, 0.0], [20.0, 10.0, 0.0]),
        ([20.0, 10.0, 0.0], [0.0, 10.0, 0.0]),
        ([0.0, 10.0, 0.0], [0.0, 0.0, 0.0]),
    ]
    .iter()
    .enumerate()
    {
        builder
            .insert_entity(line_entity(index as u128 + 1, *a, *b))
            .expect("rectangle line");
    }
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().expect("drawing"));
    controller
        .application
        .set_solid_modeler(Some(Arc::new(SolidCoreModeler::new())));
    controller
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));
    let refs: Vec<SelectionRef> = (1..=4)
        .map(|id| SelectionRef {
            document,
            entity: EntityId(id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect();
    controller.session.selection.replace(refs.clone());
    controller
        .session
        .set_tool_parameter(ToolParameter::ExtrudeDistance, ToolValue::Number(10.0))
        .expect("a positive extrude distance is legal");
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            command(
                document,
                controller.viewport_id,
                CommandId::Extended(ExtendedCommandId::Extrude),
                CommandPayload::ProfileRefs(refs),
            ),
        )
        .expect("EXTRUDE");
    assert_eq!(outcome.objects.len(), 1, "one new body");
    let body = EntityId(outcome.objects[0].0);
    let brep = stored_brep(&controller, body);
    assert!(
        brep.kernel_record.is_some(),
        "the extrusion result keeps its kernel record"
    );
    let expected = 20.0 * 10.0 * 10.0;
    assert_near(
        massprop_volume(&mut controller, body),
        expected,
        "EXTRUDE volume before snapshot",
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        snapshot.has_kernel_record(),
        "the archive needs the minor-57 kernel-record tier"
    );
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(&snapshot, PersistenceState::untitled(), Some("part".into()))
        .expect("install snapshot");
    reopened
        .application
        .set_solid_modeler(Some(Arc::new(SolidCoreModeler::new())));
    reopened
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));
    let reopened_brep = stored_brep(&reopened, body);
    assert!(
        reopened_brep.kernel_record.is_some(),
        "the record sidecar survives save/open"
    );
    assert_near(
        massprop_volume(&mut reopened, body),
        expected,
        "EXTRUDE volume after snapshot reopen",
    );
}
